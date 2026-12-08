//! The statements the checker takes, each family in a module of its own: an expression
//! evaluated for its effect, assignments, `def`, `return`, `if`, `while`, `for`, `break`,
//! `continue` and `pass`; the others are refused as planned.

mod assignments;
mod branches;
mod flow;
mod iterables;
mod loops;
mod returns;
#[cfg(test)]
mod tests;

use typy_parser::ast;

use crate::planned;
use crate::program::Checker;
use crate::typed;

impl Checker<'_> {
    /// Returns the typed form of `statement`, or nothing when it is refused, with its
    /// diagnostics recorded, or when it binds nothing, as a bare annotation.
    pub(crate) fn statement(&mut self, statement: &ast::Stmt) -> Option<typed::Stmt> {
        match statement {
            ast::Stmt::Expr(statement) => {
                Some(typed::Stmt::Expr(self.expression(&statement.value)?))
            }
            ast::Stmt::Assign(assign) => self.assign(assign),
            ast::Stmt::AnnAssign(annotated) => self.annotated(annotated),
            ast::Stmt::AugAssign(augmented) => self.augmented(augmented),
            ast::Stmt::FunctionDef(def) => {
                self.define(def);
                None
            }
            ast::Stmt::Return(ret) => self.ret(ret),
            ast::Stmt::If(statement) => self.branch(statement),
            ast::Stmt::While(statement) => self.repeat(statement),
            ast::Stmt::For(statement) => self.iterate(statement),
            ast::Stmt::Break(_) | ast::Stmt::Continue(_) => self.leave(statement),
            // `pass` does nothing, so it leaves nothing to lower.
            ast::Stmt::Pass(_) => None,
            other => self.refuse(planned::statement(other)),
        }
    }
}
