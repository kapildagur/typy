//! The lexer: the state machine that hands each part of the source to its domain.

mod brackets;
mod lines;
mod quoted;
mod tokens;

#[cfg(test)]
mod tests;

use std::collections::VecDeque;

pub use tokens::{Tokens, tokenize};

use crate::comments;
use crate::diagnostics::{Diagnostic, DiagnosticKind};
use crate::interpolation::Interpolation;
use crate::layout::{Brackets, IndentationStack};
use crate::names::{self, Keyword, ScannedName};
use crate::numbers;
use crate::source::{Cursor, Source, Span};
use crate::strings::StringPrefix;
use crate::token::{Token, TokenKind};

/// Reads the tokens of a source one at a time; an iterator that ends after
/// [`TokenKind::EndOfFile`].
#[derive(Debug, Clone)]
pub struct Lexer<'text> {
    cursor: Cursor<'text>,
    indentation: IndentationStack,
    brackets: Brackets,
    interpolations: Vec<Interpolation>,
    pending: VecDeque<Token>,
    diagnostics: Vec<Diagnostic>,
    at_line_start: bool,
    line_has_tokens: bool,
    finished: bool,
}

impl<'text> Lexer<'text> {
    /// Returns a lexer at the start of `source`.
    #[must_use]
    pub fn new(source: &Source<'text>) -> Self {
        Self {
            cursor: Cursor::new(source),
            indentation: IndentationStack::new(),
            brackets: Brackets::default(),
            interpolations: Vec::new(),
            pending: VecDeque::new(),
            diagnostics: Vec::new(),
            at_line_start: true,
            line_has_tokens: false,
            finished: false,
        }
    }

    /// Returns the diagnostics of the tokens read so far, in the order they were found.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Returns the diagnostics, ending the lexer.
    #[must_use]
    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    fn push(&mut self, kind: TokenKind, span: Span) {
        let ends_or_skips = kind.is_trivia()
            || matches!(
                kind,
                TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent | TokenKind::EndOfFile
            );
        if !ends_or_skips {
            self.line_has_tokens = true;
        }
        self.pending.push_back(Token::new(kind, span));
    }

    fn report(&mut self, kind: DiagnosticKind, span: Span) {
        self.diagnostics.push(Diagnostic::new(kind, span));
    }

    /// Reads at least one token into `pending`, or ends the input.
    fn advance(&mut self) {
        match self
            .interpolations
            .pop_if(|interpolation| interpolation.in_literal())
        {
            Some(interpolation) => self.interpolated_literal(interpolation),
            None => self.regular(),
        }
    }

    /// Reads one regular token, after the indentation when a line starts.
    fn regular(&mut self) {
        if self.at_line_start {
            self.at_line_start = false;
            self.line_start();
        }
        self.cursor
            .eat_ascii_while(|byte| matches!(byte, b' ' | b'\t' | b'\x0c'));
        let start = self.cursor.position();
        let character = self.cursor.first();
        if self.cursor.is_at_end() {
            self.end_of_input();
        } else if character == '#' {
            let kind = comments::scan(&mut self.cursor);
            self.push(TokenKind::Comment(kind), self.cursor.span_from(start));
        } else if self.cursor.at_newline() {
            self.newline(start);
        } else if character == '\\' {
            self.join_lines(start);
        } else if names::is_name_start(character) {
            self.name_or_prefixed_string(start);
        } else if character.is_ascii_digit()
            || (character == '.' && self.cursor.second().is_ascii_digit())
        {
            let kind = numbers::scan(&mut self.cursor, &mut self.diagnostics);
            self.push(TokenKind::Number(kind), self.cursor.span_from(start));
        } else if matches!(character, '\'' | '"') {
            self.string(start, StringPrefix::default());
        } else {
            self.operator_or_unknown(start);
        }
    }

    /// Reads a name, a keyword, or a string whose prefix letters start like a name.
    fn name_or_prefixed_string(&mut self, start: u32) {
        if let Some((prefix, length)) = StringPrefix::before_quote(self.cursor.rest()) {
            for _ in 0..length {
                self.cursor.bump();
            }
            if let Some((first, second)) = prefix.incompatible_letters() {
                self.report(
                    DiagnosticKind::IncompatiblePrefixes(first, second),
                    self.cursor.span_from(start),
                );
            }
            if prefix.is_formatted() || prefix.is_template() {
                self.start_interpolation(start, prefix);
            } else {
                self.string(start, prefix);
            }
            return;
        }
        match names::scan(&mut self.cursor) {
            ScannedName::Valid(keyword) => {
                let kind = keyword.map_or(TokenKind::Name, TokenKind::Keyword);
                self.push(kind, self.cursor.span_from(start));
            }
            ScannedName::EndedByInvalid {
                has_name,
                diagnostic,
            } => {
                if has_name {
                    let name = self.cursor.text_from(start);
                    let kind = Keyword::from_name(name).map_or(TokenKind::Name, TokenKind::Keyword);
                    self.push(kind, self.cursor.span_from(start));
                }
                let invalid_start = self.cursor.position();
                self.cursor.bump();
                let span = self.cursor.span_from(invalid_start);
                self.push(TokenKind::Unknown, span);
                self.report(diagnostic, span);
            }
        }
    }
}

impl Iterator for Lexer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Token> {
        loop {
            if let Some(token) = self.pending.pop_front() {
                return Some(token);
            }
            if self.finished {
                return None;
            }
            self.advance();
        }
    }
}
