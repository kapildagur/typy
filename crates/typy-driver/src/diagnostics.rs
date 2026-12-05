//! The errors of the phases and of the files a run reads and writes as `Diagnostic`s,
//! each with its code (ADR-0040, ADR-0045).

#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;

use typy_build::BuildError;
use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::Span;
use typy_parser::{ErrorClass, SyntaxError};

/// The code of each class of CPython's errors the parser and the resolver raise.
const CLASSES: [(ErrorClass, Code); 8] = [
    (ErrorClass::SyntaxError, Code::SYNTAX_ERROR),
    (ErrorClass::IndentationError, Code::INDENTATION_ERROR),
    (ErrorClass::TabError, Code::TAB_ERROR),
    (ErrorClass::MemoryError, Code::MEMORY_ERROR),
    (ErrorClass::ValueError, Code::VALUE_ERROR),
    (ErrorClass::UnicodeDecodeError, Code::UNICODE_DECODE_ERROR),
    (ErrorClass::UnicodeEncodeError, Code::UNICODE_ENCODE_ERROR),
    (ErrorClass::RecursionError, Code::RECURSION_ERROR),
];

/// Returns the bytes of `span` as a diagnostic's span.
fn range(span: Span) -> std::ops::Range<u32> {
    span.start()..span.end()
}

/// Returns the error CPython raises, `error`, with the code of its class, at its place, or
/// at none for an error without one, as CPython's `UnicodeEncodeError` for a docstring.
pub(crate) fn syntax(error: &SyntaxError) -> Diagnostic {
    let code = CLASSES
        .iter()
        .find(|(class, _)| *class == error.class())
        .map(|&(_, code)| code)
        .expect("each class of the parser's errors has a code");
    match error.place() {
        Some(span) => Diagnostic::error(code, error.message(), range(span)),
        None => Diagnostic::error_without_place(code, error.message()),
    }
}

/// Returns the lexer's `warning`, CPython's `SyntaxWarning`.
pub(crate) fn warning(warning: &typy_lexer::Diagnostic) -> Diagnostic {
    Diagnostic::warning(
        Code::SYNTAX_WARNING,
        warning.message(),
        range(warning.span()),
    )
}

/// Returns `TY1002` for the source at `path`, which cannot be read for `reason`.
pub(crate) fn unreadable(path: &Path, reason: &dyn std::fmt::Display) -> Diagnostic {
    Diagnostic::error_without_place(
        Code::SOURCE_UNREADABLE,
        format!("{} cannot be read: {reason}", path.display()),
    )
}

/// Returns `TY1003` for the output at `path`, which cannot be written for `error`.
pub(crate) fn unwritable(path: &Path, error: &io::Error) -> Diagnostic {
    Diagnostic::error_without_place(
        Code::OUTPUT_UNWRITABLE,
        format!("{} cannot be written: {error}", path.display()),
    )
}

/// Returns `TY9000`, an internal error of the compiler, which `message` describes.
pub(crate) fn internal(message: &str) -> Diagnostic {
    Diagnostic::error_without_place(
        Code::INTERNAL,
        format!("internal error: {message}; please report it"),
    )
}

/// Returns the diagnostic of `error`, which stopped a link: `TY8001` or `TY8002` for a
/// broken installation, `TY1003` for an output that cannot be written, and `TY9000` for
/// a linker driver that fails on the object file TyPy made.
pub(crate) fn build(error: &BuildError) -> Diagnostic {
    let code = match error {
        BuildError::Executable(_) | BuildError::MissingRuntime { .. } => Code::MISSING_RUNTIME,
        BuildError::LinkerNotStarted { .. } => Code::MISSING_LINKER,
        BuildError::LinkerFailed { .. } => return internal(&error.to_string()),
        BuildError::Io { path, source } => return unwritable(path, source),
    };
    Diagnostic::error_without_place(code, error.to_string())
}
