//! The error that stops a parse: CPython's message, its class and its place (SYN-01).

#[cfg(test)]
mod tests;

use std::fmt;

use typy_lexer::{DiagnosticClass, Span};

/// The exception class CPython raises for an error. A later release may add a class, as a
/// new version of CPython may raise another, so a `match` on it needs a wildcard arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorClass {
    /// `SyntaxError`.
    SyntaxError,
    /// `IndentationError`, a `SyntaxError` about indentation.
    IndentationError,
    /// `TabError`, an `IndentationError` about tabs and spaces.
    TabError,
    /// `MemoryError`, which CPython raises for a source nested deeper than its parser goes
    /// (SYN-02).
    MemoryError,
    /// `UnicodeDecodeError`, which CPython raises for an escape its codec refuses in the
    /// format spec of an f-string or a t-string, where it does not make it a
    /// `SyntaxError` as it does elsewhere.
    UnicodeDecodeError,
    /// `ValueError`, which CPython raises for a name that NFKC makes `None`, `True` or
    /// `False`, such as `None` written with U+1D40D, a bold `N`, as no identifier may
    /// hold a constant.
    ValueError,
    /// `RecursionError`, which CPython raises for a tree nested deeper than its compiler
    /// goes, a depth that depends on how CPython was built; the resolver refuses a tree
    /// deeper than any CPython compiles.
    RecursionError,
    /// `UnicodeEncodeError`, which CPython raises for a docstring holding a lone
    /// surrogate, as it encodes the docstring in UTF-8; the error has no place.
    UnicodeEncodeError,
}

impl ErrorClass {
    /// Returns CPython's name of the class, such as `IndentationError`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SyntaxError => "SyntaxError",
            Self::IndentationError => "IndentationError",
            Self::TabError => "TabError",
            Self::MemoryError => "MemoryError",
            Self::UnicodeDecodeError => "UnicodeDecodeError",
            Self::ValueError => "ValueError",
            Self::RecursionError => "RecursionError",
            Self::UnicodeEncodeError => "UnicodeEncodeError",
        }
    }

    /// Returns the class CPython raises for a lexical diagnostic of `class`. A warning
    /// CPython raises, as it does when warnings are errors, is a `SyntaxError`, and so is
    /// any other class, as every error CPython's tokenizer raises is one.
    pub(crate) const fn of_diagnostic(class: DiagnosticClass) -> Self {
        match class {
            DiagnosticClass::IndentationError => Self::IndentationError,
            DiagnosticClass::TabError => Self::TabError,
            _ => Self::SyntaxError,
        }
    }
}

/// The first error of a source, as CPython reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    class: ErrorClass,
    message: String,
    place: Option<Span>,
}

impl SyntaxError {
    /// Returns the error CPython reports with `message`, of `class`, placed at `span`: the
    /// parser's, or one a pass after it finds, as the resolver does (ADR-0033).
    #[must_use]
    pub const fn new(class: ErrorClass, message: String, span: Span) -> Self {
        Self {
            class,
            message,
            place: Some(span),
        }
    }

    /// Returns the error CPython reports with `message`, of `class`, and no place, as it
    /// reports a few errors after parsing (ADR-0034): a docstring holding a lone
    /// surrogate, or a `break` that leaves an `except*` handler through a `with`.
    #[must_use]
    pub const fn without_place(class: ErrorClass, message: String) -> Self {
        Self {
            class,
            message,
            place: None,
        }
    }

    /// Returns the class CPython raises, such as `SyntaxError`.
    #[must_use]
    pub const fn class(&self) -> ErrorClass {
        self.class
    }

    /// Returns CPython's message, such as `invalid syntax`.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the bytes CPython places the error at: from its `lineno` and `offset` to its
    /// `end_lineno` and `end_offset`, or an empty span where CPython gives no end. At the
    /// end of a source without a final newline CPython reads a newline: an empty span
    /// there is that newline, one column wide, and a span that ends there after a comment
    /// ends after it. Every error of the parser has a place; a few errors after parsing
    /// have none (ADR-0034).
    #[must_use]
    pub const fn place(&self) -> Option<Span> {
        self.place
    }

    /// Returns the place of the error, or an empty span at offset 0 for an error without
    /// one.
    #[deprecated(
        since = "0.4.0",
        note = "use `place`, which is `None` for an error without a place; `span` is removed in 0.5.0"
    )]
    #[must_use]
    pub fn span(&self) -> Span {
        self.place.unwrap_or(Span::new(0, 0))
    }
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.class.name(), self.message)
    }
}

impl std::error::Error for SyntaxError {}
