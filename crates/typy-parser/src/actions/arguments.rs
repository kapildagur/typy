//! Parameters of definitions and lambdas, and arguments of calls.

use std::sync::Arc;

use typy_lexer::Span;

use crate::ast;

/// A parameter and its default, which a parameter after `*` may lack.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct NameDefaultPair {
    pub(crate) arg: ast::Arg,
    pub(crate) value: Option<ast::Expr>,
}

/// The parameters before a `/` when one of them has a default.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SlashWithDefault {
    pub(crate) plain_names: Vec<ast::Arg>,
    pub(crate) names_with_defaults: Vec<NameDefaultPair>,
}

/// The parameters from `*` on: `*args`, the keyword-only parameters and `**kwargs`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StarEtc {
    pub(crate) vararg: Option<ast::Arg>,
    pub(crate) kwonlyargs: Vec<NameDefaultPair>,
    pub(crate) kwarg: Option<ast::Arg>,
}

/// An argument of a call after the positional ones: a keyword argument, `**mapping` among
/// them, or a `*iterable` among the keyword arguments.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum KeywordOrStarred {
    Keyword(ast::Keyword),
    Starred(ast::Expr),
}

/// Returns the parameters of a definition from the parts the `parameters` rule reads.
pub(crate) fn make_arguments(
    slash_without_default: Option<Vec<ast::Arg>>,
    slash_with_default: Option<SlashWithDefault>,
    plain_names: Option<Vec<ast::Arg>>,
    names_with_default: Option<Vec<NameDefaultPair>>,
    star_etc: Option<StarEtc>,
) -> ast::Arguments {
    let mut posonlyargs = slash_without_default.unwrap_or_default();
    let mut defaults = Vec::new();
    if let Some(slash) = slash_with_default {
        posonlyargs.extend(slash.plain_names);
        for pair in slash.names_with_defaults {
            posonlyargs.push(pair.arg);
            defaults.extend(pair.value);
        }
    }
    let mut args = plain_names.unwrap_or_default();
    for pair in names_with_default.unwrap_or_default() {
        args.push(pair.arg);
        defaults.extend(pair.value);
    }
    let (vararg, kwonly, kwarg) = star_etc.map_or((None, Vec::new(), None), |star| {
        (star.vararg, star.kwonlyargs, star.kwarg)
    });
    let (kwonlyargs, kw_defaults) = kwonly
        .into_iter()
        .map(|pair| (pair.arg, pair.value))
        .unzip();
    ast::Arguments {
        posonlyargs,
        args,
        vararg: vararg.map(Box::new),
        kwonlyargs,
        kw_defaults,
        kwarg: kwarg.map(Box::new),
        defaults,
    }
}

/// Returns the parameters of a definition that has none.
pub(crate) fn empty_arguments() -> ast::Arguments {
    make_arguments(None, None, None, None, None)
}

/// Returns the positional `*iterable` arguments among the keyword arguments.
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

/// Returns the call, of no function yet, that holds the positional arguments `args` and
/// the keyword arguments `kwargs`, whose `*iterable` items join the positional ones.
pub(crate) fn collect_call_seqs(
    mut args: Vec<ast::Expr>,
    kwargs: Option<Vec<KeywordOrStarred>>,
    span: Span,
) -> ast::Expr {
    let kwargs = kwargs.unwrap_or_default();
    args.extend(seq_extract_starred_exprs(&kwargs));
    call_of_arguments(args, seq_delete_starred_exprs(&kwargs), span)
}

/// Returns a call that only carries arguments; the `primary` rule takes them out and gives
/// them their function, as CPython's dummy name stands for it.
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

/// Returns the positional and keyword arguments a call of the `arguments` rule carries.
pub(crate) fn call_arguments(call: Option<ast::Expr>) -> (Vec<ast::Expr>, Vec<ast::Keyword>) {
    match call {
        Some(ast::Expr::Call(call)) => {
            let call = Arc::unwrap_or_clone(call);
            (call.args, call.keywords)
        }
        _ => (Vec::new(), Vec::new()),
    }
}
