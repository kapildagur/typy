//! The truth of a value (EXP-10): a `bool` is its own, and a value of another class is
//! what the `__bool__` its class finds gives, such as `int.__bool__`, or else whether
//! its `__len__` is not zero, as for a `str`; the truth of a class that has neither yet
//! is planned.

use typy_parser::ast;

use crate::planned;
use crate::program::Checker;
use typy_types::TypeId;

use crate::typed::{Expr, ExprKind, MethodRef};

impl Checker<'_> {
    /// Returns the typed form of `expression` read for its truth, a `bool`, or nothing
    /// when it is refused; `and` and `or` take the truth of each operand.
    pub(crate) fn truth(&mut self, expression: &ast::Expr) -> Option<Expr> {
        if let ast::Expr::BoolOp(operation) = expression {
            return self.either_truth(operation);
        }
        let operand = self.expression(expression)?;
        self.value_truth(operand)
    }

    /// Returns `operand`, a value already typed, read for its truth: itself when it is a
    /// `bool`, else the `Truth` of the method its class finds; or nothing when the truth
    /// of its class is refused as planned.
    pub(super) fn value_truth(&mut self, operand: Expr) -> Option<Expr> {
        if self.boolean() == Some(operand.ty) {
            return Some(operand);
        }
        let span = typy_lexer::Span::new(operand.span.start, operand.span.end);
        let found = self.truth_of(operand.ty);
        let Some((method, given)) = found else {
            let feature = format!("the truth of '{}' values is", self.class_name(operand.ty));
            let release = self.later_release(operand.ty);
            return self.refuse(planned::planned(&feature, release, span));
        };
        // A truth is a `bool`, also where `__len__` gives an `int` it is read from.
        let ty = self.boolean().unwrap_or(given);
        Some(Expr {
            kind: ExprKind::Truth {
                method,
                operand: Box::new(operand),
            },
            ty,
            span: span.start()..span.end(),
        })
    }

    /// Returns the method that gives the truth of a value of type `ty`, with its result's
    /// type: the `__bool__` its class finds, or else its `__len__`, as Python reads the
    /// truth of a class without `__bool__`; or `None` for a class with neither, or a type
    /// of more than one class.
    pub(super) fn truth_of(&self, ty: TypeId) -> Option<(MethodRef, TypeId)> {
        self.types.class_of(ty).and_then(|class| {
            self.receiver_only(class, "__bool__")
                .or_else(|| self.receiver_only(class, "__len__"))
        })
    }
}
