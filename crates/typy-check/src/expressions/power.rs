//! `**` on two `int` values, which CPython makes an `int` for an exponent of zero or more
//! and a `float` for a negative one. TyPy types it `int` when the exponent is a
//! non-negative integer literal (EXP-04), and refuses any other exponent as planned
//! until a value can be either an `int` or a `float` (EXP-27).

use typy_diagnostics::Diagnostic;
use typy_lexer::{Number, Span};
use typy_parser::ast::{self, ConstantValue};

use crate::planned;
use crate::program::Checker;
use crate::typed::MethodRef;

impl Checker<'_> {
    /// Returns the refusal of a call of `method` whose argument is `exponent`, at `span`,
    /// when the method is `int.__pow__` and the exponent is no non-negative integer
    /// literal, or `None`.
    pub(super) fn exponent(
        &self,
        method: &MethodRef,
        exponent: &ast::Expr,
        span: Span,
    ) -> Option<Diagnostic> {
        let power = self.types.class(method.class).name() == "int" && method.name == "__pow__";
        let literal = matches!(
            exponent,
            ast::Expr::Constant(constant)
                if matches!(constant.value, ConstantValue::Number(Number::Integer(_)))
        );
        (power && !literal).then(|| {
            planned::planned(
                "int ** int with an exponent other than a non-negative integer literal is",
                "0.11",
                span,
            )
        })
    }
}
