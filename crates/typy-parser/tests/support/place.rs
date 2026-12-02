//! CPython's place of a parser error: the line, offset, end line and end offset its
//! `SyntaxError` gives, from the span of the parser's error.
//!
//! CPython reads `\r\n` and a lone `\r` as `\n`, so each ends a line and is one character.
//! It counts columns in characters from 1, both on the error's first line, which holds its
//! newline while the error ends on it. A future feature it does not know is placed by its
//! `future.c` instead, in bytes from 1, each column on its own line.

use typy_lexer::{Source, TokenKind, tokenize};
use typy_parser::{ErrorClass, SyntaxError};

/// Returns CPython's place of `error` in `source`: line, offset, end line and end offset.
pub(crate) fn cpython_place(source: &Source<'_>, error: &SyntaxError) -> [i64; 4] {
    let lines = Lines::new(source);
    let span = error.place().expect("the parser places each error");
    let (start, end) = (span.start() as usize, span.end() as usize);
    if is_future_feature_error(error) {
        let (line, end_line) = (lines.line_of(start), lines.line_of(end));
        return [
            as_i64(line),
            as_i64(start - lines.start_of(line) + 1),
            as_i64(end_line),
            as_i64(end - lines.start_of(end_line) + 1),
        ];
    }
    let line = lines.line_of(start);
    // An end just after a newline is at the end of that newline's line, as CPython ends a
    // NEWLINE token.
    let after_newline = end > start && matches!(lines.text.as_bytes()[end - 1], b'\n' | b'\r');
    let end_line = lines.line_of(if after_newline { end - 1 } else { end });
    let first_line = lines.text_of(line, end_line == line);
    let column = |byte_column: usize| {
        let prefix = &first_line[..first_line.floor_char_boundary(byte_column)];
        as_i64(prefix.chars().count() - usize::from(prefix.ends_with("\r\n")) + 1)
    };
    [
        as_i64(line),
        column(start - lines.start_of(line)),
        as_i64(end_line),
        column(end - lines.start_of(end_line)) + i64::from(reaches_added_newline(source, error)),
    ]
}

/// Returns whether `error` is at CPython's place `expected`, comparing only what CPython
/// gives: nothing for an error with no place, the line for an offset of 0, which is a line
/// and no column, and the line and offset for an end not after the start, which is no end.
pub(crate) fn same_place(source: &Source<'_>, error: &SyntaxError, expected: [i64; 4]) -> bool {
    if matches!(
        error.class(),
        ErrorClass::MemoryError | ErrorClass::UnicodeDecodeError | ErrorClass::ValueError
    ) {
        return true;
    }
    let actual = cpython_place(source, error);
    let [line, offset, end_line, end_offset] = expected;
    if offset <= 0 {
        return actual[0] == line;
    }
    if end_offset <= 0 || (end_line, end_offset) <= (line, offset) {
        return actual[..2] == expected[..2];
    }
    actual == expected
}

/// Returns whether `future.c` raised `error`, for a future feature CPython does not know.
fn is_future_feature_error(error: &SyntaxError) -> bool {
    let message = error.message();
    message == "not a chance"
        || (message.starts_with("future feature ") && message.ends_with(" is not defined"))
}

/// Returns whether `error` ends at the newline CPython adds to a source without a final
/// one: an empty span at the end, or a span that ends there with a comment, as a `NEWLINE`
/// after a comment starts at the comment.
fn reaches_added_newline(source: &Source<'_>, error: &SyntaxError) -> bool {
    let text = source.text();
    let span = error.place().expect("the parser places each error");
    if span.end() as usize != text.len() || text.ends_with(['\n', '\r']) {
        return false;
    }
    span.is_empty()
        || tokenize(source)
            .tokens()
            .iter()
            .rev()
            .find(|token| {
                !matches!(
                    token.kind(),
                    TokenKind::EndOfFile | TokenKind::Newline | TokenKind::Dedent
                )
            })
            .is_some_and(|token| {
                matches!(token.kind(), TokenKind::Comment(_))
                    && token.span().end() as usize == text.len()
            })
}

/// The lines of a source, as CPython's tokenizer counts them.
struct Lines<'text> {
    text: &'text str,
    starts: Vec<usize>,
}

impl<'text> Lines<'text> {
    fn new(source: &Source<'text>) -> Self {
        let text = source.text();
        let bytes = text.as_bytes();
        let mut starts = vec![source.start() as usize];
        for (index, &byte) in bytes.iter().enumerate() {
            if byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n')) {
                starts.push(index + 1);
            }
        }
        Self { text, starts }
    }

    /// Returns the line, from 1, of the byte at `offset`.
    fn line_of(&self, offset: usize) -> usize {
        self.starts.partition_point(|&start| start <= offset).max(1)
    }

    fn start_of(&self, line: usize) -> usize {
        self.starts[line - 1]
    }

    /// Returns the text of `line`, with its newline or without it.
    fn text_of(&self, line: usize, with_newline: bool) -> &'text str {
        let end = self.starts.get(line).copied().unwrap_or(self.text.len());
        let text = &self.text[self.start_of(line)..end];
        if with_newline {
            return text;
        }
        text.strip_suffix("\r\n")
            .or_else(|| text.strip_suffix(['\n', '\r']))
            .unwrap_or(text)
    }
}

fn as_i64(value: usize) -> i64 {
    i64::try_from(value).expect("a line or a column")
}
