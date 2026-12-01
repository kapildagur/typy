//! Places in the source: what a token or a node spans, and the places CPython's helpers
//! compute from them for a node or an error.

use typy_lexer::{Span, Token};

use crate::ast;

/// Something with a place in the source, which a node or an error can be placed at.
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

impl<T: Located> Located for &T {
    fn span(&self) -> Span {
        (*self).span()
    }
}

/// Returns the span from the start of `first` to the end of `last`, as CPython's
/// `EXTRA_EXPR(first, last)`; it is empty where `last` ends before `first` starts.
pub(crate) fn span_between(first: &impl Located, last: &impl Located) -> Span {
    let start = first.span().start();
    Span::new(start, last.span().end().max(start))
}

/// Returns whether `second` starts where `first` ends, as CPython's
/// `_PyPegen_tokens_are_adjacent`.
pub(crate) fn tokens_are_adjacent(first: &impl Located, second: &impl Located) -> bool {
    first.span().end() == second.span().start()
}

/// Returns where CPython ends an error about a comprehension clause: its last `if`
/// condition, or else what it iterates over.
pub(crate) fn get_last_comprehension_item(comprehension: &ast::Comprehension) -> &ast::Expr {
    comprehension.ifs.last().unwrap_or(&comprehension.iter)
}
