//! The helpers the grammar's actions call: ports of CPython's `Parser/action_helpers.c`
//! and of the parts of `Parser/pegen.c` that build values from tokens (ADR-0026).
//!
//! Each helper keeps the name of the C function it ports, without `_PyPegen_`, so an
//! action reads as CPython's. A helper that raises returns `None`, which fails the
//! alternative as a C helper's `NULL` does. A value a rule returns that is no node of the
//! tree, such as a parameter and its default, sits with the helpers that read it. This
//! module holds the rest: the values no helper reads, the module node a parse ends with,
//! and `seq_insert_in_front`, which the rules of every section call.

mod arguments;
mod definitions;
mod errors;
mod fields;
mod imports;
mod names;
mod parameters;
mod places;
mod strings;
mod targets;

#[cfg(test)]
mod tests;

use std::sync::Arc;

pub(crate) use arguments::{
    KeywordOrStarred, call_arguments, call_of_arguments, collect_call_seqs,
    seq_delete_starred_exprs, seq_extract_starred_exprs,
};
pub(crate) use definitions::{class_def_decorators, function_def_decorators};
pub(crate) use errors::{TargetsType, expression_name};
pub(crate) use fields::ResultWithToken;
pub(crate) use imports::{alias_for_star, join_names_with_dot, seq_count_dots};
pub(crate) use names::{check_legacy_stmt, identifier};
pub(crate) use parameters::{
    NameDefaultPair, SlashWithDefault, StarEtc, empty_arguments, make_arguments,
};
pub(crate) use places::{Located, get_last_comprehension_item, span_between, tokens_are_adjacent};
pub(crate) use strings::concatenate_tstrings;
pub(crate) use targets::set_expr_context;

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

/// Returns `rest` with `first` in front, as CPython's `_PyPegen_seq_insert_in_front`.
pub(crate) fn seq_insert_in_front<T>(first: T, rest: Vec<T>) -> Vec<T> {
    let mut sequence = Vec::with_capacity(rest.len() + 1);
    sequence.push(first);
    sequence.extend(rest);
    sequence
}
