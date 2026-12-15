//! The tokens and diagnostics of a whole source, read at once.

use std::fmt::Write as _;

use super::Lexer;
use crate::diagnostics::{Diagnostic, Severity};
use crate::source::Source;
use crate::token::Token;

/// The tokens of a whole source and the diagnostics found while reading them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tokens {
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl Tokens {
    /// Returns the tokens, the last of them [`TokenKind::EndOfFile`](crate::TokenKind).
    #[must_use]
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// Returns the diagnostics in the order the lexer found them, which puts first the one
    /// CPython reports, since CPython stops at its first.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Returns whether any diagnostic is an error, which CPython would refuse the source for.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity() == Severity::Error)
    }

    /// Returns the tokens of `source` as text, which `typy build --emit tokens` writes
    /// (CLI-04): one a line, the name of its type in CPython's `tokenize`, its byte
    /// offsets, and its text in double quotes, each character outside printable ASCII, a
    /// quote and a backslash as `\u{hex}`, as the dump of a syntax tree quotes text.
    #[must_use]
    pub fn text(&self, source: &Source<'_>) -> String {
        let mut text = String::new();
        for token in &self.tokens {
            let span = token.span();
            let _ = writeln!(
                text,
                "{} {}..{} \"{}\"",
                token.kind().cpython_name(),
                span.start(),
                span.end(),
                quoted(source.slice(span))
            );
        }
        text
    }

    /// Returns the tokens and the diagnostics.
    #[must_use]
    pub fn into_parts(self) -> (Vec<Token>, Vec<Diagnostic>) {
        (self.tokens, self.diagnostics)
    }
}

/// Returns every token of `source` and every diagnostic found on the way.
#[must_use]
pub fn tokenize(source: &Source<'_>) -> Tokens {
    let mut lexer = Lexer::new(source);
    let tokens: Vec<Token> = lexer.by_ref().collect();
    let diagnostics = lexer.into_diagnostics();
    Tokens {
        tokens,
        diagnostics,
    }
}

/// Returns `text` with each character outside printable ASCII, each double quote and
/// each backslash written `\u{hex}`.
fn quoted(text: &str) -> String {
    text.chars()
        .map(|character| match character {
            ' '..='~' if character != '"' && character != '\\' => character.to_string(),
            other => format!("\\u{{{:x}}}", u32::from(other)),
        })
        .collect()
}
