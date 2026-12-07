//! `while` with its `else`, `break` and `continue`: a header block that tests, whose
//! parameters take each local the body assigns, a block for the body, which goes back to
//! the header, and one for the `else`, which runs as the test turns false. The paths that
//! leave the loop, through the `else` and at each `break`, join after it, as the branches
//! of an `if` do.

use std::collections::BTreeSet;

use typy_check::{Expr, Stmt, Target};
use typy_ir::{BlockId, Successor, Terminator, Ty};

use crate::lowerer::{Loop, Lowerer};
use crate::ownership::Lowered;

impl Lowerer<'_> {
    /// Lowers `while test: body else: orelse`.
    pub(crate) fn repeat(&mut self, test: &Expr, body: &[Stmt], orelse: &[Stmt]) {
        let mut assigned = BTreeSet::new();
        assigns(body, &mut assigned);
        let carried: Vec<usize> = assigned.into_iter().collect();
        let types: Vec<Ty> = carried
            .iter()
            .map(|&index| self.local_types[index].clone())
            .collect();
        let (header, parameters) = self.builder.add_block(&types);
        self.again(header, &carried);
        self.builder.switch_to(header);
        for (&index, &parameter) in carried.iter().zip(&parameters) {
            self.locals[index] = Lowered::owned(parameter);
        }
        let condition = self
            .expr(test)
            .value
            .expect("a test is a bool, which has a value");
        let (run, _) = self.builder.add_block(&[]);
        let (otherwise, _) = self.builder.add_block(&[]);
        self.builder.terminate(Terminator::Branch {
            condition,
            then: Successor::new(run, Vec::new()),
            otherwise: Successor::new(otherwise, Vec::new()),
        });
        let at_test = self.locals.clone();
        self.loops.push(Loop {
            header,
            carried: carried.clone(),
            breaks: Vec::new(),
        });
        self.builder.switch_to(run);
        for statement in body {
            self.statement(statement);
        }
        if self.builder.current().is_some() {
            self.again(header, &carried);
        }
        let mut ends = self.loops.pop().expect("the loop pushed itself").breaks;
        self.locals = at_test;
        self.builder.switch_to(otherwise);
        for statement in orelse {
            self.statement(statement);
        }
        if let Some(end) = self.builder.current() {
            ends.push((end, self.locals.clone()));
        }
        self.join(&ends);
    }

    /// Lowers `break`: a jump to a block of its own, which goes to the block after the
    /// loop once every path that leaves the loop is known.
    pub(crate) fn leave(&mut self) {
        let (exit, _) = self.builder.add_block(&[]);
        self.builder
            .terminate(Terminator::Jump(Successor::new(exit, Vec::new())));
        let locals = self.locals.clone();
        self.loops
            .last_mut()
            .expect("the checker takes break only in a loop")
            .breaks
            .push((exit, locals));
    }

    /// Lowers `continue`: a jump back to the loop's test.
    pub(crate) fn skip(&mut self) {
        let innermost = self
            .loops
            .last()
            .expect("the checker takes continue only in a loop");
        let (header, carried) = (innermost.header, innermost.carried.clone());
        self.again(header, &carried);
    }

    /// Ends the block being built with a jump to the loop's `header`, which takes the
    /// locals `carried`: each local's value, which the header owns.
    fn again(&mut self, header: BlockId, carried: &[usize]) {
        let arguments = carried
            .iter()
            .map(|&index| {
                let ty = self.local_types[index].clone();
                self.given(self.locals[index], &ty)
            })
            .collect();
        self.builder
            .terminate(Terminator::Jump(Successor::new(header, arguments)));
    }
}

/// Adds to `assigned` each local the statements `body` assign, those of a branch or a
/// loop in them included.
fn assigns(body: &[Stmt], assigned: &mut BTreeSet<usize>) {
    for statement in body {
        match statement {
            Stmt::Assign { targets, .. } => {
                assigned.extend(targets.iter().filter_map(|target| match target {
                    Target::Local(index) => Some(*index),
                    Target::Global(_) => None,
                }));
            }
            Stmt::If { body, orelse, .. } | Stmt::While { body, orelse, .. } => {
                assigns(body, assigned);
                assigns(orelse, assigned);
            }
            Stmt::Expr(_) | Stmt::Return(_) | Stmt::Break | Stmt::Continue => {}
        }
    }
}
