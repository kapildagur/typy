//! `while` and `for`, each with its `else`, `break` and `continue` (CST-02, SMT-03): the
//! body checked from the state before the loop, as an iteration starts with no less
//! assigned than the first. After the loop, a variable counts as assigned when the path
//! that leaves it as the test turns false or the range is used up, through the `else`,
//! and the path at each `break` assign it; after `while True:`, whose test never turns
//! false, only the paths at its `break` statements count (TYP-14).

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast::{self, ConstantValue};
use typy_types::Type;

use crate::program::{Checker, Flow};
use crate::typed;

impl Checker<'_> {
    /// Returns the typed form of `while test: body else: orelse`, or nothing when the
    /// test is refused, with the body and the `else` checked all the same.
    pub(super) fn repeat(&mut self, statement: &ast::StmtWhile) -> Option<typed::Stmt> {
        let test = self.truth(&statement.test);
        let forever = matches!(
            statement.test.as_ref(),
            ast::Expr::Constant(constant) if constant.value == ConstantValue::True
        );
        let before = self.flow();
        let (body, orelse) = self.looped(&before, (&statement.body, &statement.orelse), !forever);
        Some(typed::Stmt::While {
            test: test?,
            body,
            orelse,
        })
    }

    /// Returns the typed form of `for target in iterable: body else: orelse`, which takes
    /// a call of `range` as its iterable and binds its target to an `int` at the start of
    /// each run of the body; or nothing when the iterable or the target is refused, with
    /// the body and the `else` checked all the same. The target of a refused iterable
    /// takes the type `Error`, so its reads are not reported again (DIA-07).
    pub(super) fn iterate(&mut self, statement: &ast::StmtFor) -> Option<typed::Stmt> {
        let range = self.range(&statement.iter);
        let ty = match range {
            Some(_) => self.instance("int"),
            None => self.types.intern(Type::Error),
        };
        let before = self.flow();
        let span = statement.iter.span();
        let target = self.target(&statement.target, ty, span.start()..span.end());
        let (body, orelse) = self.looped(&before, (&statement.body, &statement.orelse), true);
        let range = range?;
        Some(typed::Stmt::ForRange {
            target: target?,
            start: range.start.map(Box::new),
            stop: Box::new(range.stop),
            step: range.step.map(Box::new),
            call: span.start()..span.end(),
            body,
            orelse,
        })
    }

    /// Returns the typed form of a loop's `body` and `orelse`, entered from the path
    /// `before`: the body checked as the loop `break` leaves, then the `else` from
    /// `before`; and joins the paths that leave the loop, the one through the `else` when
    /// the loop `ends` other than by `break`.
    fn looped(
        &mut self,
        before: &Flow,
        (body, orelse): (&[ast::Stmt], &[ast::Stmt]),
        ends: bool,
    ) -> (Vec<typed::Stmt>, Vec<typed::Stmt>) {
        self.loops.push(Vec::new());
        let body = self.block(body);
        let mut exits = self
            .loops
            .pop()
            .expect("the loop's own paths at its breaks");
        self.restore(before);
        let orelse = self.block(orelse);
        if ends {
            exits.push(self.flow());
        }
        self.join(before, &exits);
        (body, orelse)
    }

    /// Checks `break`, which leaves the loop around it with the path so far, and ends
    /// that path; or `continue`, which goes back to the loop's test and ends it too.
    /// Either outside a loop is CPython's `SyntaxError`.
    pub(super) fn leave(&mut self, statement: &ast::Stmt) -> Option<typed::Stmt> {
        let (word, typed) = match statement {
            ast::Stmt::Break(_) => ("break", typed::Stmt::Break),
            _ => ("continue", typed::Stmt::Continue),
        };
        let path = self.flow();
        let Some(breaks) = self.loops.last_mut() else {
            let span = statement.span();
            return self.refuse(Diagnostic::error(
                Code::SYNTAX_ERROR,
                format!("'{word}' outside loop"),
                span.start()..span.end(),
            ));
        };
        if matches!(typed, typed::Stmt::Break) {
            breaks.push(path);
        }
        self.end_path();
        Some(typed)
    }
}
