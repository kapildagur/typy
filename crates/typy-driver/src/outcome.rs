//! What a run gives back: the source as read, every diagnostic, and the exit status they
//! make.

#[cfg(test)]
mod tests;

use typy_diagnostics::{Code, Diagnostic, Severity};

/// How a run ended, which the command's exit status says (CLI-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    /// The run did all it was asked; warnings may have been reported.
    Success,
    /// The program has errors or cannot be built.
    Failure,
    /// The compiler failed, `TY9000`.
    Internal,
}

impl Status {
    /// Returns the exit status of the command: 0, 1 or 101.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Failure => 1,
            Self::Internal => 101,
        }
    }
}

/// The end of a run: the text of the source, which the diagnostics point into, and the
/// diagnostics, warnings first, in the order the phases reported them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub(crate) text: String,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl Outcome {
    /// Returns the text of the source, as `typy_diagnostics::render` takes it: empty when
    /// the source could not be read, and with each byte that is not UTF-8 replaced by
    /// U+FFFD.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns every diagnostic of the run.
    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Returns how the run ended: `Internal` when a diagnostic is `TY9000`, else
    /// `Failure` when one is an error, else `Success`.
    #[must_use]
    pub fn status(&self) -> Status {
        let errors = self
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity() == Severity::Error);
        let mut status = Status::Success;
        for error in errors {
            if error.code() == Code::INTERNAL {
                return Status::Internal;
            }
            status = Status::Failure;
        }
        status
    }
}
