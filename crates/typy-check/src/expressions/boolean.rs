//! `and` and `or` (EXP-09): each operand in turn until one decides, whose value is the
//! result. Their values share one type, so the `__bool__` of that type tests each; where
//! only the result's truth is read, as in a test, each operand's truth is taken instead,
//! and the operands may be of any types.

use typy_parser::ast::{self, Boolop};

use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind};

impl Checker<'_> {
    /// Returns the typed form of `a and b` or `a or b` read as a value, of the join of its
    /// operands' types, or nothing when one is refused.
    pub(super) fn either(&mut self, operation: &ast::ExprBoolOp) -> Option<Expr> {
        let values: Vec<Option<Expr>> = operation
            .values
            .iter()
            .map(|value| self.expression(value))
            .collect();
        let values: Vec<Expr> = values.into_iter().collect::<Option<_>>()?;
        let span = operation.span;
        let parts: Vec<&Expr> = values.iter().collect();
        let ty = self.joined(&parts, span)?;
        let truth = match self.boolean() {
            Some(boolean) if boolean == ty => None,
            _ => {
                let class = self.types.class_of(ty);
                let found = class.and_then(|class| self.receiver_only(class, "__bool__"));
                let Some((method, _)) = found else {
                    let feature = format!("the truth of '{}' values is", self.class_name(ty));
                    return self.refuse(planned::planned(&feature, "0.5", span));
                };
                Some(method)
            }
        };
        Some(Expr {
            kind: ExprKind::BoolOp {
                and: operation.op == Boolop::And,
                values,
                truth,
            },
            ty,
            span: span.start()..span.end(),
        })
    }

    /// Returns the typed form of `a and b` or `a or b` read for its truth: the operation
    /// on each operand's truth, a `bool`, or nothing when an operand is refused.
    pub(super) fn either_truth(&mut self, operation: &ast::ExprBoolOp) -> Option<Expr> {
        let values: Vec<Option<Expr>> = operation
            .values
            .iter()
            .map(|value| self.truth(value))
            .collect();
        let values: Vec<Expr> = values.into_iter().collect::<Option<_>>()?;
        let span = operation.span;
        Some(Expr {
            ty: values[0].ty,
            kind: ExprKind::BoolOp {
                and: operation.op == Boolop::And,
                values,
                truth: None,
            },
            span: span.start()..span.end(),
        })
    }
}
