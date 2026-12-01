//! Lexical errors and warnings, each with the message and exception class CPython 3.15 gives.
//!
//! The values a message names, such as the form of a numeric literal or the kind of an
//! interpolated string, are defined here, so every module that reports a diagnostic can use
//! them while this module uses only `source`.

mod kind;

#[cfg(test)]
mod tests;

pub(crate) use kind::MAX_DECIMAL_DIGITS;
pub use kind::{DiagnosticKind, EscapeProblem};

use crate::source::Span;

/// A lexical error or warning at a span of the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Diagnostic {
    kind: DiagnosticKind,
    span: Span,
}

impl Diagnostic {
    pub(crate) const fn new(kind: DiagnosticKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// Returns what was found.
    #[must_use]
    pub const fn kind(&self) -> DiagnosticKind {
        self.kind
    }

    /// Returns the bytes the diagnostic is about. It starts where CPython places the caret of
    /// the same error, so its line and column are those of CPython's `SyntaxError`.
    #[must_use]
    pub const fn span(&self) -> Span {
        self.span
    }

    /// Returns whether the diagnostic is an error or a warning.
    #[must_use]
    pub const fn severity(&self) -> Severity {
        self.kind.class().severity()
    }

    /// Returns CPython's message, such as `invalid decimal literal`.
    #[must_use]
    pub fn message(&self) -> String {
        self.kind.to_string()
    }
}

/// Whether a diagnostic stops a program from compiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    /// CPython refuses the source.
    Error,
    /// CPython accepts the source and warns.
    Warning,
}

/// The exception or warning class CPython raises for a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiagnosticClass {
    /// `SyntaxError`.
    SyntaxError,
    /// `IndentationError`, a subclass of `SyntaxError`.
    IndentationError,
    /// `TabError`, a subclass of `IndentationError`.
    TabError,
    /// `SyntaxWarning`.
    SyntaxWarning,
}

impl DiagnosticClass {
    /// Returns whether the class is an error or a warning.
    #[must_use]
    pub const fn severity(self) -> Severity {
        match self {
            Self::SyntaxWarning => Severity::Warning,
            Self::SyntaxError | Self::IndentationError | Self::TabError => Severity::Error,
        }
    }

    /// Returns the class's name in Python.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SyntaxError => "SyntaxError",
            Self::IndentationError => "IndentationError",
            Self::TabError => "TabError",
            Self::SyntaxWarning => "SyntaxWarning",
        }
    }
}

/// The form of a numeric literal, as a message names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LiteralForm {
    /// A decimal integer or a floating-point number.
    Decimal,
    /// A `0x` integer.
    Hexadecimal,
    /// A `0o` integer.
    Octal,
    /// A `0b` integer.
    Binary,
    /// A number ending in `j`.
    Imaginary,
}

impl LiteralForm {
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Decimal => "decimal",
            Self::Hexadecimal => "hexadecimal",
            Self::Octal => "octal",
            Self::Binary => "binary",
            Self::Imaginary => "imaginary",
        }
    }
}

/// Whether an interpolated string is an f-string or a t-string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InterpolatedKind {
    /// A formatted string literal, prefixed with `f`.
    FString,
    /// A template string literal, prefixed with `t` (Python 3.14, PEP 750).
    TString,
}

impl InterpolatedKind {
    /// Returns the prefix letter CPython's messages name the string by.
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::FString => 'f',
            Self::TString => 't',
        }
    }
}

/// A literal's value, and the diagnostics found while decoding it, in the order found.
#[derive(Debug, Clone, PartialEq)]
pub struct Decoded<T> {
    value: T,
    diagnostics: Vec<Diagnostic>,
}

impl<T> Decoded<T> {
    pub(crate) const fn new(value: T, diagnostics: Vec<Diagnostic>) -> Self {
        Self { value, diagnostics }
    }

    /// Returns the value; where the literal has an error, the value of what decoded.
    #[must_use]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Returns the errors and warnings decoding found.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Returns the value and the diagnostics.
    #[must_use]
    pub fn into_parts(self) -> (T, Vec<Diagnostic>) {
        (self.value, self.diagnostics)
    }
}
