//! The helpers the grammar's actions call: ports of CPython's `Parser/action_helpers.c`
//! and of the parts of `Parser/pegen.c` that build values from tokens (ADR-0026).
//!
//! Each helper keeps the name of the C function it ports, without `_PyPegen_`, so an
//! action reads as CPython's. A helper that raises returns `None`, which fails the
//! alternative as a C helper's `NULL` does.

mod arguments;
mod errors;
mod fields;
mod names;
mod strings;
mod targets;

#[cfg(test)]
mod tests;

pub(crate) use arguments::{
    KeywordOrStarred, NameDefaultPair, SlashWithDefault, StarEtc, call_arguments,
    call_of_arguments, collect_call_seqs, empty_arguments, make_arguments,
    seq_delete_starred_exprs, seq_extract_starred_exprs,
};
pub(crate) use errors::{TargetsType, expression_name};
pub(crate) use fields::ResultWithToken;
pub(crate) use names::{
    alias_for_star, check_legacy_stmt, class_def_decorators, function_def_decorators, identifier,
    join_names_with_dot, seq_count_dots, tokens_are_adjacent,
};
use std::sync::Arc;
pub(crate) use strings::concatenate_tstrings;
pub(crate) use targets::{get_last_comprehension_item, set_expr_context};

use typy_lexer::{Span, Token};

use crate::ast;
use crate::engine::Parser;

impl<Memo> Parser<'_, Memo> {
    /// Returns the module of `body`, with the `type: ignore` comments of its source.
    pub(crate) fn make_module(&self, body: Vec<ast::Stmt>) -> ast::Mod {
        ast::Mod::Module(Arc::new(ast::ModModule {
            body,
            type_ignores: self.type_ignores.clone(),
        }))
    }
}

/// A comparison operator and its right operand, as CPython's `CmpopExprPair`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CmpopExprPair {
    pub(crate) cmpop: ast::Cmpop,
    pub(crate) expr: ast::Expr,
}

/// A key and its value in a dict display; a `**` item has no key.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct KeyValuePair {
    pub(crate) key: Option<ast::Expr>,
    pub(crate) value: ast::Expr,
}

/// A key and its pattern in a mapping pattern, or a name and its pattern in a class
/// pattern.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct KeyPatternPair {
    pub(crate) key: ast::Expr,
    pub(crate) pattern: ast::Pattern,
}

/// Something with a place in the source, which an error can be placed at.
pub(crate) trait Located {
    /// Returns the bytes it spans.
    fn span(&self) -> Span;
}

impl Located for Token {
    fn span(&self) -> Span {
        Self::span(self)
    }
}

impl Located for ast::Expr {
    fn span(&self) -> Span {
        Self::span(self)
    }
}

impl Located for ast::Stmt {
    fn span(&self) -> Span {
        Self::span(self)
    }
}

impl Located for ast::Pattern {
    fn span(&self) -> Span {
        Self::span(self)
    }
}

impl Located for ast::Arg {
    fn span(&self) -> Span {
        self.span
    }
}

/// Returns the span from the start of `first` to the end of `last`.
pub(crate) fn span_between(first: &impl Located, last: &impl Located) -> Span {
    Span::new(
        first.span().start(),
        last.span().end().max(first.span().start()),
    )
}

impl<T: Located> Located for &T {
    fn span(&self) -> Span {
        (*self).span()
    }
}

/// Returns `rest` with `first` in front, as CPython's `_PyPegen_seq_insert_in_front`.
pub(crate) fn seq_insert_in_front<T>(first: T, rest: Vec<T>) -> Vec<T> {
    let mut sequence = Vec::with_capacity(rest.len() + 1);
    sequence.push(first);
    sequence.extend(rest);
    sequence
}
