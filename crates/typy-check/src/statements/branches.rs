//! `if`, `elif` and `else` (CST-01): the test read for its truth, then each branch
//! checked from the state before the statement. After it, a variable counts as assigned
//! when every branch that reaches the end assigns it (TYP-14), and the path ends when
//! every branch ends in a `return`.

use typy_parser::ast;

use crate::planned;
use crate::program::Checker;
use crate::typed;

/// What the statements checked so far have done on their path: whether it ended in a
/// `return`, and, in a function, whether each of its locals is assigned, or, at module
/// level, whether each module variable is, with the module statement that first
/// assigned it. A function assigns no module variable, and a module ends no path.
#[derive(Clone)]
struct Flow {
    ended: bool,
    locals: Vec<bool>,
    globals: Vec<(bool, Option<usize>)>,
}

impl Flow {
    /// Returns whether the path assigns the local of `index`; a path that ended assigns
    /// every local, as nothing after its end reads one.
    fn local(&self, index: usize) -> bool {
        self.ended || self.locals.get(index).copied().unwrap_or(false)
    }

    /// Returns whether the path assigns the module variable of `index`, and where.
    fn global(&self, index: usize) -> (bool, Option<usize>) {
        self.globals.get(index).copied().unwrap_or((false, None))
    }
}

impl Checker<'_> {
    /// Returns the typed form of `if test: body else: orelse`, or nothing when the test is
    /// refused, with the branches checked all the same.
    pub(super) fn branch(&mut self, statement: &ast::StmtIf) -> Option<typed::Stmt> {
        let test = self.truth(&statement.test);
        let before = self.flow();
        let body = self.block(&statement.body);
        let after_body = self.flow();
        self.restore(&before);
        let orelse = self.block(&statement.orelse);
        let after_orelse = self.flow();
        self.join(&before, &after_body, &after_orelse);
        Some(typed::Stmt::If {
            test: test?,
            body,
            orelse,
        })
    }

    /// Returns the typed form of the statements of a branch, each checked in turn. A
    /// `def` in a branch binds its name only when the branch runs, as a nested function
    /// does, so it is refused as planned with them.
    fn block(&mut self, statements: &[ast::Stmt]) -> Vec<typed::Stmt> {
        let mut typed = Vec::new();
        for statement in statements {
            if let ast::Stmt::FunctionDef(def) = statement {
                let feature = "functions defined in an if statement are";
                self.diagnostics
                    .push(planned::planned(feature, "0.9", def.span));
                continue;
            }
            typed.extend(self.statement(statement));
        }
        typed
    }

    /// Returns what the path checked so far has done.
    fn flow(&self) -> Flow {
        let (locals, globals) = match &self.scope {
            Some(scope) => (
                scope.locals.iter().map(|local| local.assigned).collect(),
                Vec::new(),
            ),
            None => (
                Vec::new(),
                self.variables
                    .iter()
                    .map(|variable| (variable.assigned, variable.assigned_at))
                    .collect(),
            ),
        };
        Flow {
            ended: self.ended,
            locals,
            globals,
        }
    }

    /// Takes the state of `flow` again, so a branch starts where the statement did; a
    /// variable the other branch first bound is unassigned.
    fn restore(&mut self, flow: &Flow) {
        self.ended = flow.ended;
        match &mut self.scope {
            Some(scope) => {
                for (index, local) in scope.locals.iter_mut().enumerate() {
                    local.assigned = flow.locals.get(index).copied().unwrap_or(false);
                }
            }
            None => {
                for (index, variable) in self.variables.iter_mut().enumerate() {
                    (variable.assigned, variable.assigned_at) = flow.global(index);
                }
            }
        }
    }

    /// Joins the paths of two branches that started from `before`, the second's state
    /// being the checker's: a variable is assigned where both assign it, and a module
    /// variable one branch leaves unassigned keeps the statement that assigned it before,
    /// so a call after the statement is not proved to find it (ADR-0049).
    fn join(&mut self, before: &Flow, first: &Flow, second: &Flow) {
        self.ended = first.ended && second.ended;
        match &mut self.scope {
            Some(scope) => {
                for (index, local) in scope.locals.iter_mut().enumerate() {
                    local.assigned = first.local(index) && second.local(index);
                }
            }
            None => {
                for (index, variable) in self.variables.iter_mut().enumerate() {
                    variable.assigned = first.global(index).0 && second.global(index).0;
                    if !variable.assigned {
                        variable.assigned_at = before.global(index).1;
                    }
                }
            }
        }
    }
}
