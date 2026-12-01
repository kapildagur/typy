//! The error for two expressions in brackets without a comma between them:
//! CPython's `_PyPegen_raise_error_for_missing_comma`.

use typy_lexer::Span;

use super::{column_on_line, line_start};
use crate::actions::check_legacy_stmt;
use crate::ast;
use crate::engine::Parser;

/// CPython's message for a missing comma.
const MISSING_COMMA: &str = "invalid syntax. Perhaps you forgot a comma?";

impl<Memo> Parser<'_, Memo> {
    /// Raises CPython's error for two expressions in brackets without a comma between them;
    /// outside brackets, or after `print` or `exec`, the alternative fails.
    pub(crate) fn raise_error_for_missing_comma<T>(
        &mut self,
        first: &ast::Expr,
        second: &ast::Expr,
    ) -> Option<T> {
        if check_legacy_stmt(first) || self.bracket_depth(self.mark().checked_sub(1)?) == 0 {
            return None;
        }
        let span = first.span();
        let text = self.source();
        let first_line = line_start(text, span.start() as usize);
        let last_line = line_start(text, span.end() as usize);
        if last_line == first_line {
            return self.raise_known_range(first, second, MISSING_COMMA);
        }
        // A first expression over several lines, such as strings joined across lines, is
        // placed on its last line, from the column it starts at on its first line, which
        // can be after its end, and then has no end.
        let start = column_on_line(text, last_line, span.start() as usize - first_line);
        let error = if start <= span.end() {
            Span::new(start, span.end())
        } else {
            Span::empty(start)
        };
        self.raise(MISSING_COMMA, error);
        None
    }
}
