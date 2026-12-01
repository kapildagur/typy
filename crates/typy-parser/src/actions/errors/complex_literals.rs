//! The parts of a complex literal in a pattern, such as `1 + 2j`: CPython's
//! `_PyPegen_ensure_real` and `_PyPegen_ensure_imaginary`.

use crate::ast;
use crate::engine::Parser;

impl<Memo> Parser<'_, Memo> {
    /// Returns `number` when it is a real number; an imaginary one raises CPython's error.
    pub(crate) fn ensure_real(&mut self, number: ast::Expr) -> Option<ast::Expr> {
        if is_imaginary(&number) == Some(false) {
            return Some(number);
        }
        self.raise_known_location(&number, "real number required in complex literal")
    }

    /// Returns `number` when it is an imaginary number; a real one raises CPython's error.
    pub(crate) fn ensure_imaginary(&mut self, number: ast::Expr) -> Option<ast::Expr> {
        if is_imaginary(&number) == Some(true) {
            return Some(number);
        }
        self.raise_known_location(&number, "imaginary number required in complex literal")
    }
}

/// Returns whether a number constant is imaginary, or `None` for another expression.
fn is_imaginary(expression: &ast::Expr) -> Option<bool> {
    let ast::Expr::Constant(constant) = expression else {
        return None;
    };
    let ast::ConstantValue::Number(number) = &constant.value else {
        return None;
    };
    Some(matches!(number, typy_lexer::Number::Imaginary(_)))
}
