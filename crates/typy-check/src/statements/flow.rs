//! The paths of statements: the state of the path being checked, taken before a
//! compound statement, taken again for each of its branches, and the paths that reach
//! its end joined after it (TYP-14).

use typy_parser::ast;

use crate::planned;
use crate::program::{Checker, Flow};
use crate::typed;

impl Checker<'_> {
    /// Returns the typed form of the statements of a branch or a loop's body, each
    /// checked in turn. A `def` there binds its name only when the statement runs, as a
    /// nested function does, so it is refused as planned with them.
    pub(super) fn block(&mut self, statements: &[ast::Stmt]) -> Vec<typed::Stmt> {
        let mut typed = Vec::new();
        for statement in statements {
            if let ast::Stmt::FunctionDef(def) = statement {
                let feature = "functions defined in an if statement or a loop are";
                self.diagnostics
                    .push(planned::planned(feature, "0.9", def.span));
                continue;
            }
            typed.extend(self.statement(statement));
        }
        typed
    }

    /// Returns what the path checked so far has done.
    pub(super) fn flow(&self) -> Flow {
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

    /// Takes the state of `flow` again, so a branch starts where its statement did; a
    /// variable another branch first bound is unassigned.
    pub(super) fn restore(&mut self, flow: &Flow) {
        self.ended = flow.ended;
        match &mut self.scope {
            Some(scope) => {
                for (index, local) in scope.locals.iter_mut().enumerate() {
                    local.assigned = flow.locals.get(index).copied().unwrap_or(false);
                }
            }
            None => {
                for (index, variable) in self.variables.iter_mut().enumerate() {
                    (variable.assigned, variable.assigned_at) =
                        flow.globals.get(index).copied().unwrap_or((false, None));
                }
            }
        }
    }

    /// Joins `paths`, which started from `before` and reach the end of their statement:
    /// a variable is assigned where every path assigns it, and the path ends when each
    /// does, or when none reaches the end. A module variable a path leaves unassigned
    /// keeps the statement that assigned it before, so a call after the statement is not
    /// proved to find it (ADR-0049).
    pub(super) fn join(&mut self, before: &Flow, paths: &[Flow]) {
        self.ended = paths.iter().all(|path| path.ended);
        match &mut self.scope {
            Some(scope) => {
                for (index, local) in scope.locals.iter_mut().enumerate() {
                    local.assigned = paths.iter().all(|path| path.local(index));
                }
            }
            None => {
                for (index, variable) in self.variables.iter_mut().enumerate() {
                    let assigned = paths.iter().all(|path| path.global(index).0);
                    let at = paths
                        .iter()
                        .find_map(|path| path.globals.get(index).and_then(|&(_, at)| at));
                    variable.assigned = assigned;
                    variable.assigned_at = if assigned { at } else { before.global(index).1 };
                }
            }
        }
    }

    /// Ends the path being checked, after which every local counts as assigned, as no
    /// statement after the end runs to read one.
    pub(super) fn end_path(&mut self) {
        self.ended = true;
        for local in self.scope.iter_mut().flat_map(|scope| &mut scope.locals) {
            local.assigned = true;
        }
    }
}
