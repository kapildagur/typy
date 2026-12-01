//! The check of a module's future imports, which CPython's `compile` runs on the tree it
//! parsed, `ast.parse` included, as its `future.c` does.

#[cfg(test)]
mod tests;

use crate::ast;
use crate::errors::{ErrorClass, SyntaxError};

/// The features `from __future__ import` may name, as CPython 3.15's `future.c` knows them.
const FEATURES: [&str; 10] = [
    "nested_scopes",
    "generators",
    "division",
    "absolute_import",
    "with_statement",
    "print_function",
    "unicode_literals",
    "barry_as_FLUFL",
    "generator_stop",
    "annotations",
];

/// The bytes of an unknown feature's name CPython's message holds, as its `%.100s` cuts it.
const NAME_BYTES: usize = 100;

/// Returns the error CPython raises for the first feature it does not know in the future
/// imports that open the module, after its docstring, if any. An import of a feature
/// further down is no future import, and CPython's `ast.parse` accepts it.
///
/// # Errors
///
/// Returns `not a chance` for `braces`, and `future feature X is not defined` for another
/// unknown feature, at the feature's alias.
pub(super) fn check_future_imports(module: &ast::ModModule) -> Result<(), SyntaxError> {
    let docstring = module.body.first().is_some_and(is_docstring);
    for statement in &module.body[usize::from(docstring)..] {
        let ast::Stmt::ImportFrom(import) = statement else {
            break;
        };
        if import.level != Some(0) || import.module.as_deref() != Some("__future__") {
            break;
        }
        for alias in &import.names {
            check_feature(alias)?;
        }
    }
    Ok(())
}

/// Returns whether `statement` is a docstring, as CPython's `_PyAST_GetDocString` reads
/// one: an expression statement whose value is a `str` constant.
fn is_docstring(statement: &ast::Stmt) -> bool {
    let ast::Stmt::Expr(statement) = statement else {
        return false;
    };
    matches!(
        &*statement.value,
        ast::Expr::Constant(constant) if matches!(constant.value, ast::ConstantValue::Text(_))
    )
}

/// Returns the error for an alias of a future import whose feature CPython does not know.
fn check_feature(alias: &ast::Alias) -> Result<(), SyntaxError> {
    let name = alias.name.as_str();
    if FEATURES.contains(&name) {
        return Ok(());
    }
    let message = if name == "braces" {
        "not a chance".to_owned()
    } else {
        // `%.100s` drops a character the cut leaves incomplete, as CPython decodes the
        // bytes it keeps.
        let shown = &name[..name.floor_char_boundary(NAME_BYTES)];
        format!("future feature {shown} is not defined")
    };
    Err(SyntaxError::new(
        ErrorClass::SyntaxError,
        message,
        alias.span,
    ))
}
