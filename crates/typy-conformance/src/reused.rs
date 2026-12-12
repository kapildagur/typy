//! CPython's instructions on a program, counted once and reused while the program's text
//! and the interpreter stay as they were (ADR-0054): cachegrind takes about three
//! seconds a program on CPython, three quarters of the suite's time, and counts the same
//! work again each time, as neither depends on TyPy.

#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use crate::measure;
use crate::program::Program;

/// Returns the instructions the CPython `python`, named `interpreter`, runs `program` in:
/// those kept at `path` when the interpreter and the program's text are the same as
/// then, or those cachegrind counts now, which are kept there for the next run.
///
/// # Panics
///
/// Panics when the program or the kept count cannot be read or written.
#[must_use]
pub(crate) fn cpython_instructions(
    program: &Program,
    (python, interpreter): (&OsStr, &str),
    path: &Path,
) -> u64 {
    let source = fs::read_to_string(&program.path).expect("a program");
    let kept = fs::read_to_string(path).unwrap_or_default();
    if let Some(count) = reused(&kept, interpreter, &source) {
        return count;
    }
    let count = measure::instructions(&[python, OsStr::new("-I"), program.path.as_os_str()]);
    fs::create_dir_all(path.parent().expect("a file's folder")).expect("the folder of the count");
    fs::write(path, entry(count, interpreter, &source)).expect("the count is kept");
    count
}

/// Returns the text that keeps `count`, the instructions of the interpreter `interpreter`
/// on the program `source`: the count, the interpreter, and the program's whole text, so
/// a count is reused only for that very text, with no hash that two texts could share.
pub(crate) fn entry(count: u64, interpreter: &str, source: &str) -> String {
    format!("{count}\n{interpreter}\n{source}")
}

/// Returns the count `kept` holds, when it was counted with `interpreter` on `source`.
pub(crate) fn reused(kept: &str, interpreter: &str, source: &str) -> Option<u64> {
    let (count, rest) = kept.split_once('\n')?;
    let (counted_with, counted_on) = rest.split_once('\n')?;
    (counted_with == interpreter && counted_on == source)
        .then(|| count.parse().ok())
        .flatten()
}
