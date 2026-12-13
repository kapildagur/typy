//! `**` of numbers, whose result CPython gives a class the operands' types do not fix.
//! Two `int` values make an `int` for an exponent of zero or more and a `float` for a
//! negative one, so TyPy types it `int` when the exponent is a non-negative integer
//! literal (EXP-04) and refuses any other exponent as planned until a value can be
//! either (EXP-27). With a `float` operand CPython makes a `complex` of a negative base
//! and a finite exponent with a fraction, so TyPy types it `float` when the exponent is
//! an `int` or a literal with no fraction, or the base a literal of zero or more, and
//! refuses any other as planned until a value can be either (EXP-31).

use typy_diagnostics::Diagnostic;
use typy_lexer::{Number, Span};
use typy_parser::ast::{self, ConstantValue, Unaryop};
use typy_types::TypeId;

use crate::planned;
use crate::program::Checker;
use crate::typed::MethodRef;

impl Checker<'_> {
    /// Returns the refusal of `operation`, a call of `method` whose exponent has the type
    /// `exponent`, at `span`, when the method is a power whose result may be of another
    /// class than the one it is typed, or `None`.
    pub(super) fn exponent(
        &self,
        method: &MethodRef,
        operation: &ast::ExprBinOp,
        exponent: TypeId,
        span: Span,
    ) -> Option<Diagnostic> {
        match (self.types.class(method.class).name(), method.name.as_str()) {
            ("int", "__pow__") => (!matches!(
                literal(&operation.right),
                Some(Literal::Integer { negative: false })
            ))
            .then(|| {
                planned::planned(
                    "int ** int with an exponent other than a non-negative integer literal is",
                    "0.11",
                    span,
                )
            }),
            ("float", "__pow__" | "__rpow__") => {
                let whole_exponent = self
                    .types
                    .class_of(exponent)
                    .is_some_and(|class| self.types.class(class).name() == "int")
                    || matches!(literal(&operation.right), Some(Literal::Integer { .. }))
                    || matches!(
                        literal(&operation.right),
                        Some(Literal::Float(value)) if value.fract() == 0.0 || value.is_infinite()
                    );
                let base_not_negative = match literal(&operation.left) {
                    Some(Literal::Integer { negative }) => !negative,
                    Some(Literal::Float(value)) => value.is_sign_positive(),
                    None => false,
                };
                (!whole_exponent && !base_not_negative).then(|| {
                    planned::planned(
                        "float ** float with a base that may be negative and an exponent \
                         that may have a fraction, which may give a complex, is",
                        "0.11",
                        span,
                    )
                })
            }
            _ => None,
        }
    }
}

/// A number written as a literal, with a sign or without.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Literal {
    /// An integer, negative when written with `-`.
    Integer { negative: bool },
    /// A float, with its sign.
    Float(f64),
}

/// Returns the literal `expression` is, a number with `+` or `-` before it or without,
/// or `None` for another expression.
fn literal(expression: &ast::Expr) -> Option<Literal> {
    match expression {
        ast::Expr::Constant(constant)
            if let ConstantValue::Number(Number::Integer(_)) = constant.value =>
        {
            Some(Literal::Integer { negative: false })
        }
        ast::Expr::Constant(constant)
            if let ConstantValue::Number(Number::Float(value)) = constant.value =>
        {
            Some(Literal::Float(value))
        }
        ast::Expr::UnaryOp(operation) if matches!(operation.op, Unaryop::UAdd | Unaryop::USub) => {
            let negative = operation.op == Unaryop::USub;
            Some(match literal(&operation.operand)? {
                Literal::Integer { negative: inner } => Literal::Integer {
                    negative: negative != inner,
                },
                Literal::Float(value) => Literal::Float(if negative { -value } else { value }),
            })
        }
        _ => None,
    }
}
