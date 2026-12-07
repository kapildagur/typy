//! `if`, `elif` and `else` (CST-01): the test read for its truth, then each branch
//! checked from the state before the statement. After it, a variable counts as assigned
//! when every branch that reaches the end assigns it (TYP-14), and the path ends when
//! every branch ends.

use typy_parser::ast;

use crate::program::Checker;
use crate::typed;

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
        self.join(&before, &[after_body, after_orelse]);
        Some(typed::Stmt::If {
            test: test?,
            body,
            orelse,
        })
    }
}
