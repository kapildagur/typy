//! The errors the actions raise: CPython's `RAISE_` macros, each placing its error as the
//! macro of the same name places it.

mod call_arguments;
mod complex_literals;
mod expression_names;
mod invalid_targets;
mod missing_comma;

use typy_lexer::{Diagnostic, Span};

pub(crate) use expression_names::expression_name;
pub(crate) use invalid_targets::TargetsType;

use super::{Located, span_between};
use crate::engine::Parser;
use crate::errors::ErrorClass;

impl<Memo> Parser<'_, Memo> {
    /// `RAISE_SYNTAX_ERROR`: an error at the furthest token read.
    pub(crate) fn raise_syntax_error<T>(&mut self, message: impl Into<String>) -> Option<T> {
        let span = self.error_span(self.furthest());
        self.raise(message, span);
        None
    }

    /// `RAISE_INDENTATION_ERROR`: an `IndentationError` at the furthest token read.
    pub(crate) fn raise_indentation_error<T>(&mut self, message: impl Into<String>) -> Option<T> {
        let span = self.error_span(self.furthest());
        self.raise_class(ErrorClass::IndentationError, message, span);
        None
    }

    /// `RAISE_SYNTAX_ERROR_ON_NEXT_TOKEN`: an error at the token after the last one read.
    pub(crate) fn raise_on_next_token<T>(&mut self, message: impl Into<String>) -> Option<T> {
        let span = self.error_span(self.mark());
        self.raise(message, span);
        None
    }

    /// `RAISE_SYNTAX_ERROR_KNOWN_LOCATION`: an error at `node`.
    pub(crate) fn raise_known_location<T>(
        &mut self,
        node: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        self.raise(message, node.span());
        None
    }

    /// `RAISE_SYNTAX_ERROR_KNOWN_RANGE`: an error from the start of `first` to the end of
    /// `last`.
    pub(crate) fn raise_known_range<T>(
        &mut self,
        first: &impl Located,
        last: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        self.raise(message, span_between(first, last));
        None
    }

    /// `RAISE_SYNTAX_ERROR_STARTING_FROM`: an error from the start of `node` to where
    /// CPython's tokenizer stands, after the furthest token read. CPython counts that end
    /// one column short of the tokenizer, so it ends at the character before it.
    pub(crate) fn raise_starting_from<T>(
        &mut self,
        node: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        let start = node.span().start();
        let furthest = self.token_at(self.furthest()).span();
        // The empty NEWLINE at the end of a source without a final newline is the one
        // CPython adds, after which its tokenizer stands, so the end is the text's end.
        let added_newline = furthest.is_empty()
            && furthest.end() as usize == self.source().len()
            && !self.source().ends_with(['\n', '\r']);
        let end = if added_newline {
            furthest.end()
        } else {
            character_before(self.source(), furthest.end())
        };
        self.raise(message, Span::new(start, end.max(start)));
        None
    }

    /// An error with no end at the last character of `node`, as CPython places `':'
    /// expected after dictionary key`: on the line `node` starts on, at the column its last
    /// character has on the line it ends on.
    pub(crate) fn raise_at_last_character<T>(
        &mut self,
        node: &impl Located,
        message: impl Into<String>,
    ) -> Option<T> {
        let span = node.span();
        let text = self.source();
        let end = span.end() as usize;
        let last_column = (end - line_start(text, end)).saturating_sub(1);
        let place = column_on_line(text, line_start(text, span.start() as usize), last_column);
        self.raise(message, Span::empty(place));
        None
    }

    /// Raises a lexical diagnostic of a literal's value, with its class and place (DIA-14).
    pub(crate) fn raise_diagnostic<T>(&mut self, diagnostic: &Diagnostic) -> Option<T> {
        let class = ErrorClass::of_diagnostic(diagnostic.kind().class());
        self.raise_class(class, diagnostic.message(), diagnostic.span());
        None
    }
}

/// Returns the start of the line that holds the byte at `offset`.
fn line_start(text: &str, offset: usize) -> usize {
    text[..offset]
        .rfind(['\n', '\r'])
        .map_or(0, |index| index + 1)
}

/// Returns where CPython places a byte column it counted on another line, on the line that
/// starts at `start`: `column` bytes into it, at most at its end, and at the start of the
/// character that byte falls in, as CPython counts a character cut short as one.
fn column_on_line(text: &str, start: usize, column: usize) -> u32 {
    let end = text[start..]
        .find(['\n', '\r'])
        .map_or(text.len(), |index| start + index);
    let mut place = (start + column).min(end);
    while !text.is_char_boundary(place) {
        place -= 1;
    }
    u32::try_from(place).unwrap_or(u32::MAX)
}

/// Returns the start of the character before `offset`.
fn character_before(text: &str, offset: u32) -> u32 {
    text[..offset as usize]
        .char_indices()
        .next_back()
        .map_or(0, |(index, _)| u32::try_from(index).unwrap_or(offset))
}
