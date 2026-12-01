//! Where CPython places a node and an error: a node's span, as `EXTRA` gives it, and an
//! error at a token, which differs for the tokens CPython's parser gives no column.

use typy_lexer::{Span, TokenKind};

use super::{Mark, Parser};

impl<Memo> Parser<'_, Memo> {
    /// Returns the span from the token at `start` to the end of the last token read, as
    /// CPython places a node from its first item to its last: a `NEWLINE`, `INDENT`,
    /// `DEDENT` or `ENDMARKER` at the end is not part of it.
    pub(crate) fn span_from(&self, start: Mark) -> Span {
        let first = self.token_at(start).span();
        let last = self.tokens[..self.position.min(self.tokens.len())]
            .iter()
            .rev()
            .find(|token| {
                !matches!(
                    token.kind(),
                    TokenKind::Newline
                        | TokenKind::Indent
                        | TokenKind::Dedent
                        | TokenKind::EndOfFile
                )
            });
        match last {
            Some(last) if self.position > start && last.span().end() >= first.start() => {
                Span::new(first.start(), last.span().end())
            }
            _ => Span::empty(first.start()),
        }
    }

    /// Returns where CPython places an error at the token at `mark` that names no node, as
    /// `RAISE_SYNTAX_ERROR` and `RAISE_SYNTAX_ERROR_ON_NEXT_TOKEN` place it: the token, or
    /// for a token without a column, the character before where the tokenizer stands, with
    /// no end. Standing at the start of a line it has read, CPython gives that line and no
    /// column, and the error is empty there.
    pub(crate) fn error_span(&self, mark: Mark) -> Span {
        let token = self.token_at(mark);
        if has_column(token.kind()) {
            return token.span();
        }
        Span::empty(self.before_standing(token.span().end()))
    }

    /// Returns where CPython places an error at the token at `mark` that names it, as
    /// `RAISE_SYNTAX_ERROR_KNOWN_LOCATION` places it: the token, or for a token without a
    /// column, its line and no column, and the error is empty at the line's start.
    pub(crate) fn token_place(&self, mark: Mark) -> Span {
        let token = self.token_at(mark);
        if has_column(token.kind()) {
            return token.span();
        }
        let before = self.before_standing(token.span().end()) as usize;
        let line_start = self.text[..before]
            .rfind(['\n', '\r'])
            .map_or(0, |newline| newline + 1);
        Span::empty(u32::try_from(line_start).unwrap_or_default())
    }

    /// Returns the line, from 1, that the byte at `offset` is on.
    pub(crate) fn line_number(&self, offset: u32) -> u32 {
        let bytes = self.text.as_bytes();
        let ends = bytes[..offset as usize]
            .iter()
            .enumerate()
            .filter(|&(index, &byte)| {
                byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n'))
            })
            .count();
        u32::try_from(ends).map_or(u32::MAX, |ends| ends + 1)
    }

    /// Returns the offset of the character before `standing`, where CPython's tokenizer
    /// stands after a token without a column, as CPython's text has it: one newline for
    /// each `\r\n`, and one at the end where the source has none. Standing at the start of
    /// a line with more to read, CPython gives no column, and the offset is that start.
    fn before_standing(&self, standing: u32) -> u32 {
        let read = &self.text[..standing as usize];
        let before = if read.len() < self.text.len() {
            if read.is_empty() || read.ends_with(['\n', '\r']) {
                return standing;
            }
            read.char_indices()
                .next_back()
                .map_or(0, |(index, _)| index)
        } else if read.ends_with("\r\n") {
            read.len() - 2
        } else if read.ends_with(['\n', '\r']) {
            read.len() - 1
        } else {
            read.len()
        };
        u32::try_from(before).unwrap_or(standing)
    }
}

/// Returns whether CPython's parser gives a token of `kind` a column: all but an `INDENT`,
/// a `DEDENT` and the `ENDMARKER`, which its tokenizer makes without text.
const fn has_column(kind: TokenKind) -> bool {
    !matches!(
        kind,
        TokenKind::Indent | TokenKind::Dedent | TokenKind::EndOfFile
    )
}
