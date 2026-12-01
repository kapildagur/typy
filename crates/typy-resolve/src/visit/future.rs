//! The future imports that open a module, as CPython's `future.c` reads them for the
//! first pass: whether `annotations` is among them, and where the last one is.

#[cfg(test)]
mod tests;

use typy_lexer::Span;
use typy_parser::ast;

/// What the future imports that open a module give the first pass, CPython's
/// `_PyFutureFeatures`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct FutureFeatures {
    /// Whether `from __future__ import annotations` is among them.
    pub(crate) annotations: bool,
    /// The place of the last of them; `None` when the module opens with none.
    pub(crate) location: Option<Span>,
}

impl FutureFeatures {
    /// Returns the features of the `from __future__` imports that open `module`, after its
    /// docstring if it has one, as CPython's `future_parse` finds them. The parser has
    /// refused a feature CPython does not know already.
    pub(crate) fn of(module: &ast::ModModule) -> Self {
        let mut features = Self::default();
        let docstring = module.body.first().is_some_and(is_docstring);
        for statement in &module.body[usize::from(docstring)..] {
            let ast::Stmt::ImportFrom(import) = statement else {
                break;
            };
            if import.level != Some(0) || import.module.as_deref() != Some("__future__") {
                break;
            }
            features.annotations |= import.names.iter().any(|alias| alias.name == "annotations");
            features.location = Some(import.span);
        }
        features
    }
}

/// Returns whether `statement` is a docstring, as CPython's `_PyAST_GetDocString` reads
/// one: an expression statement whose value is a `str` constant.
pub(crate) fn is_docstring(statement: &ast::Stmt) -> bool {
    let ast::Stmt::Expr(statement) = statement else {
        return false;
    };
    matches!(
        &*statement.value,
        ast::Expr::Constant(constant) if matches!(constant.value, ast::ConstantValue::Text(_))
    )
}
