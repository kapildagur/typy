//! A diagnostic: what is wrong with a program, where, and how to fix it when that is
//! certain.

#[cfg(test)]
mod tests;

use std::fmt;
use std::ops::Range;

use crate::code::Code;

/// Whether a diagnostic stops the build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Severity {
    /// The program is refused.
    Error,
    /// The program is built, and the diagnostic is shown.
    Warning,
}

/// Writes the severity as the header of a diagnostic names it: `error` or `warning`.
impl fmt::Display for Severity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
        })
    }
}

/// A span of the source besides the one a diagnostic points at, with what it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    span: Range<u32>,
    message: String,
}

impl Label {
    /// Returns the bytes of the source the label underlines.
    #[must_use]
    pub fn span(&self) -> Range<u32> {
        self.span.clone()
    }

    /// Returns what the label says of its span.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

/// How to fix what a diagnostic reports: a sentence, and the corrected text when the fix
/// is certain (DIA-05).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Help {
    message: String,
    replacement: Option<(Range<u32>, String)>,
}

impl Help {
    /// Returns a help of one sentence.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            replacement: None,
        }
    }

    /// Returns a help of one sentence whose fix is certain: `span`, within one line,
    /// replaced by `text`.
    #[must_use]
    pub fn replace(message: impl Into<String>, span: Range<u32>, text: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            replacement: Some((span, text.into())),
        }
    }

    /// Returns the sentence.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the span to replace and its replacement, when the fix is certain.
    #[must_use]
    pub fn replacement(&self) -> Option<(Range<u32>, &str)> {
        self.replacement
            .as_ref()
            .map(|(span, text)| (span.clone(), text.as_str()))
    }
}

/// What is wrong with a program: a code, a severity, one sentence, the bytes of the
/// source it points at, if any, and what helps a reader find and fix it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    code: Code,
    severity: Severity,
    message: String,
    span: Range<u32>,
    placed: bool,
    span_label: Option<String>,
    labels: Vec<Label>,
    // Boxed, so a `Result` whose error is a diagnostic stays small.
    help: Option<Box<Help>>,
}

impl Diagnostic {
    /// Returns an error with `code` and `message`, pointing at the bytes `span`.
    #[must_use]
    pub fn error(code: Code, message: impl Into<String>, span: Range<u32>) -> Self {
        Self::new(code, Severity::Error, message.into(), span)
    }

    /// Returns a warning with `code` and `message`, pointing at the bytes `span`.
    #[must_use]
    pub fn warning(code: Code, message: impl Into<String>, span: Range<u32>) -> Self {
        Self::new(code, Severity::Warning, message.into(), span)
    }

    /// Returns an error with `code` and `message` that points at no bytes of the source,
    /// such as a file that cannot be read or a tool that is not installed; its message
    /// names the file or the tool.
    #[must_use]
    pub fn error_without_place(code: Code, message: impl Into<String>) -> Self {
        Self {
            placed: false,
            ..Self::new(code, Severity::Error, message.into(), 0..0)
        }
    }

    fn new(code: Code, severity: Severity, message: String, span: Range<u32>) -> Self {
        Self {
            code,
            severity,
            message,
            span,
            placed: true,
            span_label: None,
            labels: Vec::new(),
            help: None,
        }
    }

    /// Returns the diagnostic with what its own span shows, written under it.
    #[must_use]
    pub fn with_span_label(mut self, message: impl Into<String>) -> Self {
        self.span_label = Some(message.into());
        self
    }

    /// Returns the diagnostic with another span of the source and what it shows.
    #[must_use]
    pub fn with_label(mut self, span: Range<u32>, message: impl Into<String>) -> Self {
        self.labels.push(Label {
            span,
            message: message.into(),
        });
        self
    }

    /// Returns the diagnostic with how to fix it.
    #[must_use]
    pub fn with_help(mut self, help: Help) -> Self {
        self.help = Some(Box::new(help));
        self
    }

    /// Returns the code.
    #[must_use]
    pub const fn code(&self) -> Code {
        self.code
    }

    /// Returns the severity.
    #[must_use]
    pub const fn severity(&self) -> Severity {
        self.severity
    }

    /// Returns the sentence that says what is wrong.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the bytes of the source the diagnostic points at, or `0..0` for one that
    /// points at none.
    #[must_use]
    pub fn span(&self) -> Range<u32> {
        self.span.clone()
    }

    /// Returns whether the diagnostic points at bytes of the source.
    #[must_use]
    pub const fn is_placed(&self) -> bool {
        self.placed
    }

    /// Returns what the diagnostic's own span shows, if anything.
    #[must_use]
    pub fn span_label(&self) -> Option<&str> {
        self.span_label.as_deref()
    }

    /// Returns the other spans and what each shows, in the order they were added.
    #[must_use]
    pub fn labels(&self) -> &[Label] {
        &self.labels
    }

    /// Returns how to fix what the diagnostic reports, if a help is given.
    #[must_use]
    pub fn help(&self) -> Option<&Help> {
        self.help.as_deref()
    }
}
