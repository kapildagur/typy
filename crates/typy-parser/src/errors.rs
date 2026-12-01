//! The error that stops a parse: CPython's message, its class and its place (SYN-01).

#[cfg(test)]
mod tests;

use std::fmt;

use typy_lexer::Span;

/// The exception class CPython raises for an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
        }
    }
}

/// The first error of a source, as CPython reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    class: ErrorClass,
    message: String,
    span: Span,
}

impl SyntaxError {
    pub(crate) const fn new(class: ErrorClass, message: String, span: Span) -> Self {
        Self {
            class,
            message,
            span,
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
    /// `end_lineno` and `end_offset`, or an empty span where CPython gives no end.
    #[must_use]
    pub const fn span(&self) -> Span {
        self.span
    }
}

impl fmt::Display for SyntaxError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.class.name(), self.message)
    }
}

impl std::error::Error for SyntaxError {}
