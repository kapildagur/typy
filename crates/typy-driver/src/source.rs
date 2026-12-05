//! The source of a run: a file named `.py`, read as UTF-8 (SRC-05, SRC-06).

use std::ffi::OsStr;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::MAX_SOURCE_LENGTH;

use crate::diagnostics::unreadable;

/// Returns the text of the source at `path`, or the text to show its diagnostic in, which
/// is empty for a source that cannot be read, and the diagnostic.
///
/// At most one byte more than the lexer takes is read, so a larger file is refused
/// without reading it all.
pub(crate) fn read(path: &Path) -> Result<String, (String, Diagnostic)> {
    if path.extension() != Some(OsStr::new("py")) {
        let message = format!(
            "{} is not a Python source: its name does not end with .py",
            path.display()
        );
        let refused = Diagnostic::error_without_place(Code::SOURCE_NAME, message);
        return Err((String::new(), refused));
    }
    let mut bytes = Vec::new();
    let limit = MAX_SOURCE_LENGTH as u64 + 1;
    File::open(path)
        .and_then(|file| file.take(limit).read_to_end(&mut bytes))
        .map_err(|error| (String::new(), unreadable(path, &error)))?;
    if bytes.len() > MAX_SOURCE_LENGTH {
        let reason = format!("it is larger than {MAX_SOURCE_LENGTH} bytes, the most TyPy reads");
        return Err((String::new(), unreadable(path, &reason)));
    }
    String::from_utf8(bytes).map_err(|error| not_utf8(path, &error))
}

/// Returns the text of a source that is not UTF-8, each invalid byte replaced by
/// U+FFFD, and CPython's `SyntaxError` for it at its first invalid byte.
fn not_utf8(path: &Path, error: &std::string::FromUtf8Error) -> (String, Diagnostic) {
    let bytes = error.as_bytes();
    let valid = error.utf8_error().valid_up_to();
    // The lines before the byte, the last of them the byte's own.
    let line = bytes[..valid].split(|&byte| byte == b'\n').count();
    let message = format!(
        "Non-UTF-8 code starting with '\\x{:02x}' in file {} on line {line}, but no \
         encoding declared; see https://peps.python.org/pep-0263/ for details",
        bytes[valid],
        path.display()
    );
    // The text before the first invalid byte is kept as it is, and the byte becomes
    // U+FFFD, three bytes long, which the diagnostic points at.
    let start = u32::try_from(valid).expect("a source of 16 MiB at most");
    let diagnostic = Diagnostic::error(Code::SYNTAX_ERROR, message, start..start + 3);
    (String::from_utf8_lossy(bytes).into_owned(), diagnostic)
}
