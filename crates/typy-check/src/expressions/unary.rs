//! Unary operators, as Python calls them: `-a`, `+a` and `~a` as the method of the
//! operand's class, `__neg__`, `__pos__` or `__invert__`, which gives the result's type,
//! and `not a` as the other `bool` than the operand's truth.

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast::{self, Unaryop};
use typy_types::{ClassId, TypeId};

use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind, MethodRef};

/// Each unary operator but `not`, with how Python writes it and its method.
const OPERATORS: [(Unaryop, &str, &str); 3] = [
    (Unaryop::USub, "-", "__neg__"),
    (Unaryop::UAdd, "+", "__pos__"),
    (Unaryop::Invert, "~", "__invert__"),
];

impl Checker<'_> {
    /// Returns the typed form of `OP operand`: the operand checked first, then the method
    /// of its class Python calls; or, for `not`, the other `bool` than the operand's
    /// truth, which is the language's own rule (EXP-10).
    pub(super) fn unary(&mut self, operation: &ast::ExprUnaryOp) -> Option<Expr> {
        let span = operation.span;
        let Some(&(_, symbol, name)) = OPERATORS
            .iter()
            .find(|(operator, ..)| *operator == operation.op)
        else {
            let truth = self.truth(&operation.operand)?;
            return Some(Expr {
                ty: truth.ty,
                kind: ExprKind::Not(Box::new(truth)),
                span: span.start()..span.end(),
            });
        };
        let operand = self.expression(&operation.operand)?;
        let class = self.types.class_of(operand.ty);
        let found = class.and_then(|class| self.receiver_only(class, name));
        let Some((method, ty)) = found else {
            // A method a later release plans that takes the operand alone is planned
            // (ADR-0051).
            let planned = class.and_then(|class| {
                let release = self
                    .find_method(class, name)?
                    .planned
                    .iter()
                    .find(|planned| planned.signature.parameters().len() == 1)?
                    .release
                    .clone();
                Some((self.types.class(class).name().to_owned(), release))
            });
            if let Some((class, release)) = planned {
                let feature = format!("the operator {symbol} on '{class}' values is");
                return self.refuse(planned::planned(&feature, &release, span));
            }
            let message = format!(
                "bad operand type for unary {symbol}: '{}'",
                self.class_name(operand.ty)
            );
            return self.refuse(Diagnostic::error(
                Code::UNSUPPORTED_OPERATION,
                message,
                span.start()..span.end(),
            ));
        };
        // CPython 3.15 deprecates `~` of a `bool` and 3.16 refuses it, so TyPy refuses it
        // as 3.16 does (DAT-19).
        if name == "__invert__" && self.boolean() == Some(operand.ty) {
            return self.refuse(Diagnostic::error(
                Code::UNSUPPORTED_OPERATION,
                format!("bad operand type for unary {symbol}: 'bool'"),
                span.start()..span.end(),
            ));
        }
        Some(Expr {
            kind: ExprKind::UnaryOp {
                method,
                operand: Box::new(operand),
            },
            ty,
            span: span.start()..span.end(),
        })
    }

    /// Returns the overload of the method `name` of `class` that takes its receiver alone,
    /// and the type it returns.
    pub(super) fn receiver_only(&self, class: ClassId, name: &str) -> Option<(MethodRef, TypeId)> {
        let found = self.find_method(class, name)?;
        let (overload, signature) = found
            .overloads
            .iter()
            .enumerate()
            .find(|(_, signature)| signature.parameters().len() == 1)?;
        let method = MethodRef {
            class: found.owner,
            name: name.to_owned(),
            overload,
        };
        Some((method, signature.returns()))
    }
}
