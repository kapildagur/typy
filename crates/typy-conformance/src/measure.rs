//! Running and measuring: CPython's run of a program, TyPy's build of it, a build's run,
//! with the runtime's figures when it counts them, and the instructions cachegrind
//! counts.

#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use typy_driver::{Mode, Outcome, Request, Stage};

/// What a run gave: its exit status, or none for a run a signal ended, and its output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ran {
    /// The exit status.
    pub(crate) status: Option<i32>,
    /// What it wrote to standard output.
    pub(crate) stdout: Vec<u8>,
    /// What it wrote to standard error.
    pub(crate) stderr: Vec<u8>,
}

impl From<Output> for Ran {
    fn from(output: Output) -> Self {
        Self {
            status: output.status.code(),
            stdout: output.stdout,
            stderr: output.stderr,
        }
    }
}

/// Returns the output of `command`, run with no input.
fn output(command: &mut Command) -> Output {
    command
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|error| panic!("{command:?} does not start: {error}"))
}

/// Returns CPython's run of `source` with the interpreter `python`, isolated from the
/// user's settings and environment.
#[must_use]
pub(crate) fn cpython(python: &OsStr, source: &Path) -> Ran {
    output(Command::new(python).arg("-I").arg(source)).into()
}

/// Returns what names the CPython `python` exactly: its version and build, and the path,
/// size and modification time of its executable, so a rebuilt or replaced interpreter
/// is told apart.
///
/// # Panics
///
/// Panics when the interpreter does not start or fails, which fails the suite.
#[must_use]
pub fn interpreter(python: &OsStr) -> String {
    let probe = "import os, sys; s = os.stat(sys.executable); \
                 print(sys.version.replace('\\n', ' '), sys.executable, s.st_size, s.st_mtime_ns)";
    let ran = output(Command::new(python).args(["-I", "-c", probe]));
    assert!(
        ran.status.success(),
        "{} does not name itself: {ran:?}",
        python.display()
    );
    String::from_utf8_lossy(&ran.stdout).trim_end().to_owned()
}

/// Builds `source` in `mode` into `program`, linking with the runtime of the TyPy home
/// `home`.
#[must_use]
pub(crate) fn build(source: &Path, mode: Mode, program: &Path, home: &Path) -> Outcome {
    let request = Request::new(source, Stage::Program)
        .with_mode(mode)
        .with_output(program)
        .with_home(home);
    typy_driver::run(&request)
}

/// Returns the run of `program`.
#[must_use]
pub(crate) fn run(program: &Path) -> Ran {
    output(&mut Command::new(program)).into()
}

/// Returns the run of `program`, built with the runtime that counts, and the figures
/// the runtime writes to file descriptor 3, which a shell opens on `figures` before it
/// becomes the program. The environment sits at the top of the stack, so its size moves
/// the peak resident memory by whole pages: the run has none but the `PWD=/` the shell
/// sets, the same when the figures are recorded and when they are checked.
#[must_use]
pub(crate) fn run_measured(program: &Path, figures: &Path) -> (Ran, String) {
    let ran = output(
        Command::new("/bin/sh")
            .env_clear()
            .current_dir("/")
            .arg("-c")
            .arg("exec \"$0\" 3>\"$1\"")
            .arg(program)
            .arg(figures),
    );
    let text = fs::read_to_string(figures).unwrap_or_default();
    (ran.into(), text)
}

/// Returns the instructions `command` executes, as Valgrind's cachegrind counts them,
/// with its log in a file of its own so the command's output is untouched.
#[must_use]
pub(crate) fn instructions(command: &[&OsStr]) -> u64 {
    let folder = tempfile::tempdir().expect("a folder");
    let log = folder.path().join("cachegrind.log");
    let mut log_file = OsString::from("--log-file=");
    log_file.push(&log);
    let _ = output(
        Command::new("valgrind")
            .args([
                "--tool=cachegrind",
                "--cache-sim=no",
                "--cachegrind-out-file=/dev/null",
            ])
            .arg(log_file)
            .args(command),
    );
    let text = fs::read_to_string(&log).expect("cachegrind's log");
    // The log is the panic's message when it names no count.
    counted(&text)
        .ok_or(text)
        .expect("cachegrind's log names the instructions")
}

/// Returns the instructions a log of cachegrind counts, on its line `I refs:`, whose
/// number has commas between its groups of digits.
fn counted(log: &str) -> Option<u64> {
    let (_, number) = log.lines().find_map(|line| line.split_once("I refs:"))?;
    number.trim().replace(',', "").parse().ok()
}
