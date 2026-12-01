//! Decorated definitions: a function or a class with the decorators written above it.

use std::sync::Arc;

use crate::ast;

/// Returns the function definition with its decorators; its place stays the `def`'s, as
/// CPython places it.
pub(crate) fn function_def_decorators(
    decorators: Vec<ast::Expr>,
    function: ast::Stmt,
) -> ast::Stmt {
    decorated(decorators, function)
}

/// Returns the class definition with its decorators; its place stays the `class`'s, as
/// CPython places it.
pub(crate) fn class_def_decorators(decorators: Vec<ast::Expr>, class: ast::Stmt) -> ast::Stmt {
    decorated(decorators, class)
}

/// Returns a definition with its decorators; the grammar passes no other statement.
fn decorated(decorators: Vec<ast::Expr>, mut definition: ast::Stmt) -> ast::Stmt {
    match &mut definition {
        ast::Stmt::FunctionDef(function) => Arc::make_mut(function).decorator_list = decorators,
        ast::Stmt::AsyncFunctionDef(function) => {
            Arc::make_mut(function).decorator_list = decorators;
        }
        ast::Stmt::ClassDef(class) => Arc::make_mut(class).decorator_list = decorators,
        _ => {}
    }
    definition
}
