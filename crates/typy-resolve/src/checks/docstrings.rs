//! The docstring of a module, a class or a function, which CPython's code generator
//! encodes in UTF-8 after it expands its tabs, and so refuses when it holds a lone
//! surrogate.

use typy_lexer::Text;
use typy_parser::ast::{self, ConstantValue};
use typy_parser::{ErrorClass, SyntaxError};

/// The columns between tab stops, as Python's `str.expandtabs` sets them by default.
const TAB_SIZE: usize = 8;

/// Returns the statements of `body` after its docstring, or all of them when it has none,
/// or the `UnicodeEncodeError` CPython raises for a docstring holding a lone surrogate,
/// which has no place.
pub(super) fn check_docstring(body: &[ast::Stmt]) -> Result<&[ast::Stmt], SyntaxError> {
    let Some((ast::Stmt::Expr(statement), rest)) = body.split_first() else {
        return Ok(body);
    };
    let ast::Expr::Constant(constant) = &*statement.value else {
        return Ok(body);
    };
    let ConstantValue::Text(text) = &constant.value else {
        return Ok(body);
    };
    match encoding_error(text) {
        Some(message) => Err(SyntaxError::without_place(
            ErrorClass::UnicodeEncodeError,
            message,
        )),
        None => Ok(rest),
    }
}

/// Returns the message of the `UnicodeEncodeError` CPython's UTF-8 codec raises for `text`
/// with its tabs expanded, or none when it holds no lone surrogate: the first run of
/// surrogates, by its positions in the expanded text.
fn encoding_error(text: &Text) -> Option<String> {
    let mut position = 0;
    let mut column = 0;
    let mut run: Option<(usize, usize, u32)> = None;
    for code_point in text.code_points() {
        let width = match code_point {
            0x09 => TAB_SIZE - column % TAB_SIZE,
            _ => 1,
        };
        let surrogate = (0xD800..=0xDFFF).contains(&code_point);
        match (&mut run, surrogate) {
            (Some((_, end, _)), true) => *end = position,
            (Some(_), false) => break,
            (None, true) => run = Some((position, position, code_point)),
            (None, false) => {}
        }
        column = if matches!(code_point, 0x0A | 0x0D) {
            0
        } else {
            column + width
        };
        position += width;
    }
    let (start, end, first) = run?;
    Some(if start == end {
        format!(
            "'utf-8' codec can't encode character '\\u{first:04x}' in position {start}: surrogates not allowed"
        )
    } else {
        format!(
            "'utf-8' codec can't encode characters in position {start}-{end}: surrogates not allowed"
        )
    })
}
