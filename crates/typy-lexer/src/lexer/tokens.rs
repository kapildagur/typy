//! The tokens and diagnostics of a whole source, read at once.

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
