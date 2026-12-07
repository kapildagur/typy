//! `while` with its `else`, `break` and `continue` (CST-02, SMT-03): the test read for its
//! truth, and the body checked from the state before the loop, as an iteration starts
//! with no less assigned than the first. After the loop, a variable counts as assigned
//! when the path that leaves it as the test turns false, through the `else`, and the
//! path at each `break` assign it; after `while True:`, whose test never turns false,
//! only the paths at its `break` statements count (TYP-14).

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast::{self, ConstantValue};

use crate::program::Checker;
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
        self.loops.push(Vec::new());
        let body = self.block(&statement.body);
        let mut exits = self
            .loops
            .pop()
            .expect("the loop's own paths at its breaks");
        self.restore(&before);
        let orelse = self.block(&statement.orelse);
        if !forever {
            exits.push(self.flow());
        }
        self.join(&before, &exits);
        Some(typed::Stmt::While {
            test: test?,
            body,
            orelse,
        })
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
