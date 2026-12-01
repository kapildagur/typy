//! Parameters of definitions and lambdas: the parts the `parameters` rules read, and the
//! `arguments` node CPython builds of them.

use typy_lexer::Token;

use crate::ast;
use crate::engine::Parser;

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
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct StarEtc {
    pub(crate) vararg: Option<ast::Arg>,
    pub(crate) kwonlyargs: Vec<NameDefaultPair>,
    pub(crate) kwarg: Option<ast::Arg>,
}

impl<Memo> Parser<'_, Memo> {
    /// Returns the parameter with the type comment of `token`, if it has one.
    pub(crate) fn add_type_comment_to_arg(
        &self,
        mut arg: ast::Arg,
        token: Option<Token>,
    ) -> ast::Arg {
        if token.is_some() {
            arg.type_comment = self.new_type_comment(token);
        }
        arg
    }

    /// Returns one parameter and its default, with the type comment of `token`.
    pub(crate) fn name_default_pair(
        &self,
        arg: ast::Arg,
        value: Option<ast::Expr>,
        token: Option<Token>,
    ) -> NameDefaultPair {
        NameDefaultPair {
            arg: self.add_type_comment_to_arg(arg, token),
            value,
        }
    }
}

/// Returns the parameters of a definition or a lambda from the parts its `parameters` rule
/// reads, as CPython's `_PyPegen_make_arguments`: those before a `/` are positional-only,
/// and their defaults come before the defaults of those after it.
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
        split_defaults(slash.names_with_defaults, &mut posonlyargs, &mut defaults);
    }
    let mut args = plain_names.unwrap_or_default();
    split_defaults(
        names_with_default.unwrap_or_default(),
        &mut args,
        &mut defaults,
    );
    let StarEtc {
        vararg,
        kwonlyargs,
        kwarg,
    } = star_etc.unwrap_or_default();
    let (kwonlyargs, kw_defaults) = kwonlyargs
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

/// Returns the parameters of a definition or a lambda that has none.
pub(crate) fn empty_arguments() -> ast::Arguments {
    make_arguments(None, None, None, None, None)
}

/// Appends positional parameters to `names` and their defaults to `defaults`; the grammar
/// gives each of them a default.
fn split_defaults(
    pairs: Vec<NameDefaultPair>,
    names: &mut Vec<ast::Arg>,
    defaults: &mut Vec<ast::Expr>,
) {
    for pair in pairs {
        names.push(pair.arg);
        defaults.extend(pair.value);
    }
}
