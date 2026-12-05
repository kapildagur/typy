//! The type of each expression the checker takes, in the order Python evaluates them
//! (EXP-01): integer constants, names, binary operators and calls; the others are
//! refused as planned.

mod calls;
mod operators;
#[cfg(test)]
mod tests;

use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::Number;
use typy_parser::ast::{self, ConstantValue};

use crate::planned;
use crate::program::Checker;
use crate::typed::{Constant, Expr, ExprKind};

impl Checker<'_> {
    /// Returns the typed form of `expression`, or nothing when it is refused, with its
    /// diagnostics recorded.
    pub(crate) fn expression(&mut self, expression: &ast::Expr) -> Option<Expr> {
        let span = expression.span();
        match expression {
            ast::Expr::Constant(constant) => match &constant.value {
                ConstantValue::Number(Number::Integer(value)) => Some(Expr {
                    kind: ExprKind::Constant(Constant::Int(value.clone())),
                    ty: self.instance("int"),
                    span: span.start()..span.end(),
                }),
                _ => self.refuse(planned::expression(expression)),
            },
            ast::Expr::BinOp(operation) => self.binary(operation),
            ast::Expr::Call(call) => self.call(call),
            ast::Expr::Name(name) => self.name(name),
            other => self.refuse(planned::expression(other)),
        }
    }

    /// Refuses a name read as a value: a built-in function or class, which are values
    /// from later releases, or a name nothing binds.
    fn name(&mut self, name: &ast::ExprName) -> Option<Expr> {
        let span = name.span;
        if self.builtins.function(&name.id).is_some() {
            return self.refuse(planned::planned("functions as values are", "0.9", span));
        }
        if self.builtins.class(&name.id).is_some() {
            return self.refuse(planned::planned("classes as values are", "0.6", span));
        }
        self.refuse(undefined(&name.id, span))
    }
}

/// Returns CPython's error for a name nothing binds (`TY2004`).
pub(crate) fn undefined(name: &str, span: typy_lexer::Span) -> Diagnostic {
    Diagnostic::error(
        Code::UNDEFINED_NAME,
        format!("name '{name}' is not defined"),
        span.start()..span.end(),
    )
}
