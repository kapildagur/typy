//! The lexer of TyPy: Python 3.15 source text to tokens, as CPython's tokenizer reads it.
//!
//! The token stream is the one CPython 3.15's `tokenize` module gives, comments and
//! non-logical newlines included, except that a run of an f-string's literal text is one
//! token with its doubled braces, and no middle token is empty. Each lexical error carries
//! the message and the exception class CPython reports, and lexing goes on after it.
//!
//! ```
//! use typy_lexer::{Keyword, Source, TokenKind, tokenize};
//!
//! let source = Source::new("def area(side: float) -> float:\n    return side ** 2\n")?;
//! let tokens = tokenize(&source);
//! assert!(!tokens.has_errors());
//! let first = tokens.tokens()[0];
//! assert_eq!(first.kind(), TokenKind::Keyword(Keyword::Def));
//! assert_eq!(source.slice(first.span()), "def");
//! # Ok::<(), typy_lexer::SourceError>(())
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod comments;
mod diagnostics;
mod interpolation;
mod layout;
mod lexer;
mod names;
mod numbers;
mod operators;
mod source;
mod strings;
mod token;

#[cfg(test)]
mod tests;

pub use comments::CommentKind;
pub use diagnostics::{
    Decoded, Diagnostic, DiagnosticClass, DiagnosticKind, EscapeProblem, InterpolatedKind,
    LiteralForm, Severity,
};
pub use lexer::{Lexer, Tokens, tokenize};
pub use names::{Keyword, SoftKeyword, normalize_name};
pub use numbers::{Integer, Number, NumberKind, decode_number};
pub use operators::{Operator, OperatorGroup};
pub use source::{LineIndex, MAX_SOURCE_LENGTH, Position, Source, SourceError, Span};
pub use strings::{
    InterpolatedPiece, Quotes, StringPrefix, StringValue, Text, decode_interpolated_text,
    decode_string, interpolated_pieces,
};
pub use token::{Token, TokenKind};
