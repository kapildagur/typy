//! Arguments of calls and class definitions: positional, keyword and starred, carried by a
//! call of no function until the rule that read them takes them out.

use std::sync::Arc;

use typy_lexer::Span;

use crate::ast;

/// An argument of a call after the positional ones: a keyword argument, `**mapping` among
/// them, or a `*iterable` among the keyword arguments.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum KeywordOrStarred {
    Keyword(ast::Keyword),
    Starred(ast::Expr),
}

/// Returns the `*iterable` arguments among the keyword arguments, which are positional.
pub(crate) fn seq_extract_starred_exprs(kwargs: &[KeywordOrStarred]) -> Vec<ast::Expr> {
    kwargs
        .iter()
        .filter_map(|item| match item {
            KeywordOrStarred::Starred(expr) => Some(expr.clone()),
            KeywordOrStarred::Keyword(_) => None,
        })
        .collect()
}

/// Returns the keyword arguments without the `*iterable` arguments among them.
pub(crate) fn seq_delete_starred_exprs(kwargs: &[KeywordOrStarred]) -> Vec<ast::Keyword> {
    kwargs
        .iter()
        .filter_map(|item| match item {
            KeywordOrStarred::Keyword(keyword) => Some(keyword.clone()),
            KeywordOrStarred::Starred(_) => None,
        })
        .collect()
}

/// Returns the call that carries the positional arguments `args` and the keyword arguments
/// `kwargs`, whose `*iterable` items follow the positional ones, as CPython's
/// `_PyPegen_collect_call_seqs`.
pub(crate) fn collect_call_seqs(
    mut args: Vec<ast::Expr>,
    kwargs: Option<Vec<KeywordOrStarred>>,
    span: Span,
) -> ast::Expr {
    let kwargs = kwargs.unwrap_or_default();
    args.extend(seq_extract_starred_exprs(&kwargs));
    call_of_arguments(args, seq_delete_starred_exprs(&kwargs), span)
}

/// Returns a call that only carries arguments, of an empty name as CPython's call of
/// `_PyPegen_dummy_name`: the rule that reads the arguments builds the call of its own
/// function from them.
pub(crate) fn call_of_arguments(
    args: Vec<ast::Expr>,
    keywords: Vec<ast::Keyword>,
    span: Span,
) -> ast::Expr {
    let func = ast::Expr::Name(Arc::new(ast::ExprName {
        id: String::new(),
        ctx: ast::ExprContext::Load,
        span,
    }));
    ast::Expr::Call(Arc::new(ast::ExprCall {
        func: Box::new(func),
        args,
        keywords,
        span,
    }))
}

/// Returns the positional and keyword arguments a call of the `arguments` rule carries, or
/// none for a call without them.
pub(crate) fn call_arguments(call: Option<ast::Expr>) -> (Vec<ast::Expr>, Vec<ast::Keyword>) {
    match call {
        Some(ast::Expr::Call(call)) => {
            let mut call = Arc::unwrap_or_clone(call);
            (
                std::mem::take(&mut call.args),
                std::mem::take(&mut call.keywords),
            )
        }
        _ => (Vec::new(), Vec::new()),
    }
}
