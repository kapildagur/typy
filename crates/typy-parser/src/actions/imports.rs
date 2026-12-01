//! Import statements: dotted module names, the level of a relative import, and the checks
//! CPython makes on a `from` import.

use std::sync::Arc;

use typy_lexer::{Operator, Span, Token, TokenKind};

use super::{identifier, span_between};
use crate::ast;
use crate::engine::Parser;

impl<Memo> Parser<'_, Memo> {
    /// Returns the `from` import of the module `module`, as CPython checks it:
    /// `lazy from __future__` is refused at `lazy`, and `from __future__ import
    /// barry_as_FLUFL` makes `<>` the inequality operator and `!=` an error from there on.
    pub(crate) fn checked_from_import(
        &mut self,
        dots: &[Token],
        module: ast::Expr,
        names: Vec<ast::Alias>,
        lazy: Option<Token>,
        span: Span,
    ) -> Option<ast::Stmt> {
        let module = identifier(module);
        let level = seq_count_dots(dots);
        if level == 0 && module == "__future__" {
            if let Some(lazy) = lazy {
                return self
                    .raise_known_location(&lazy, "lazy from __future__ import is not allowed");
            }
            if names.iter().any(|alias| alias.name == "barry_as_FLUFL") {
                self.barry_as_bdfl = true;
            }
        }
        Some(ast::Stmt::ImportFrom(Arc::new(ast::StmtImportFrom {
            module: Some(module),
            names,
            level: Some(level),
            is_lazy: Some(i32::from(lazy.is_some())),
            span,
        })))
    }

    /// Returns whether the inequality operator `token` is refused: `!=` after
    /// `from __future__ import barry_as_FLUFL`, which raises CPython's error. Before that
    /// import the engine reads no `<>`, so `!=` is the only operator to check.
    pub(crate) fn check_barry_as_flufl(&mut self, token: Token) -> bool {
        if self.barry_as_bdfl && self.text(token) != "<>" {
            self.raise_syntax_error::<()>("with Barry as BDFL, use '<>' instead of '!='");
            return true;
        }
        false
    }
}

/// Returns the dotted name `first.second` as one `Name`, as an import names a module; it
/// spans both names and what lies between them.
pub(crate) fn join_names_with_dot(first: ast::Expr, second: ast::Expr) -> ast::Expr {
    let span = span_between(&first, &second);
    let id = format!("{}.{}", identifier(first), identifier(second));
    ast::Expr::Name(Arc::new(ast::ExprName {
        id,
        ctx: ast::ExprContext::Load,
        span,
    }))
}

/// Returns the level of a relative import: one for each `.` and three for each `...`,
/// which the tokenizer reads as one token.
pub(crate) fn seq_count_dots(dots: &[Token]) -> i32 {
    dots.iter()
        .map(|token| match token.kind() {
            TokenKind::Operator(Operator::Ellipsis) => 3,
            _ => 1,
        })
        .sum()
}

/// Returns the alias `*` of `from module import *`, placed at the `*`.
pub(crate) fn alias_for_star(span: Span) -> ast::Alias {
    ast::Alias {
        name: "*".to_owned(),
        asname: None,
        span,
    }
}
