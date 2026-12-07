//! The truth of a value (EXP-10): a `bool` is its own, and a value of another class is
//! what the `__bool__` its class finds gives, such as `int.__bool__`; the truth of a
//! class TyPy does not give it for yet, such as `str` by its `__len__`, is planned.

use typy_parser::ast;

use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind};

impl Checker<'_> {
    /// Returns the typed form of `expression` read for its truth, a `bool`, or nothing
    /// when it is refused; `and` and `or` take the truth of each operand.
    pub(crate) fn truth(&mut self, expression: &ast::Expr) -> Option<Expr> {
        if let ast::Expr::BoolOp(operation) = expression {
            return self.either_truth(operation);
        }
        let operand = self.expression(expression)?;
        if self.boolean() == Some(operand.ty) {
            return Some(operand);
        }
        let span = expression.span();
        let found = self
            .types
            .class_of(operand.ty)
            .and_then(|class| self.receiver_only(class, "__bool__"));
        let Some((method, ty)) = found else {
            let feature = format!("the truth of '{}' values is", self.class_name(operand.ty));
            return self.refuse(planned::planned(&feature, "0.5", span));
        };
        Some(Expr {
            kind: ExprKind::Truth {
                method,
                operand: Box::new(operand),
            },
            ty,
            span: span.start()..span.end(),
        })
    }
}
