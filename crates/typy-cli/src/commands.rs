//! The commands: each runs the driver, writes its diagnostics to standard error, and
//! gives the exit status (CLI-06).

#[cfg(test)]
mod tests;

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command as Process, ExitStatus};

use typy_diagnostics::{Code, Diagnostic, render};
use typy_driver::{Request, Stage, Status};

use crate::args::{Build, Check, Command, Emit, Run};

/// The status of `typy run` when its program cannot be started, as a shell gives for a
/// command it cannot execute.
const NOT_STARTED: u8 = 126;

/// Runs `command` and returns the exit status.
pub(crate) fn run(command: &Command) -> u8 {
    match command {
        Command::Build(build) => built(build),
        Command::Run(program) => ran(program),
        Command::Check(Check { file }) => report(&Request::new(file, Stage::Check)).code(),
    }
}

/// Runs `typy build`.
fn built(build: &Build) -> u8 {
    let stage = build.emit.map_or(Stage::Program, Emit::stage);
    let request = Request::new(&build.file, stage).with_mode(build.mode.mode());
    let request = match &build.output {
        Some(output) => request.with_output(output),
        None => request,
    };
    report(&request).code()
}

/// Runs `typy run`: builds the program in a new temporary folder, runs it with the
/// arguments, removes the folder, and returns the program's status.
fn ran(run: &Run) -> u8 {
    let folder = match tempfile::Builder::new().prefix("typy-run-").tempdir() {
        Ok(folder) => folder,
        Err(error) => {
            let message = format!(
                "{} cannot be written: {error}",
                std::env::temp_dir().display()
            );
            let refused = Diagnostic::error_without_place(Code::OUTPUT_UNWRITABLE, message);
            eprintln!("{}", render(&refused, "", ""));
            return Status::Failure.code();
        }
    };
    let program = folder.path().join(run.file.file_stem().unwrap_or_default());
    let request = Request::new(&run.file, Stage::Program)
        .with_mode(run.mode.mode())
        .with_output(&program);
    let status = report(&request);
    if status != Status::Success {
        return status.code();
    }
    finished(
        &program,
        Process::new(&program).args(&run.arguments).status(),
    )
}

/// Returns the status of `typy run` for the program at `path`, which ended with
/// `status`: its own, `128` and the signal for a program a signal ended, as a shell
/// gives, and `NOT_STARTED` for one that did not start.
fn finished(path: &Path, status: io::Result<ExitStatus>) -> u8 {
    match status {
        Ok(status) => {
            let code = status.code().unwrap_or(128 + status.signal().unwrap_or(0));
            u8::try_from(code).unwrap_or(u8::MAX)
        }
        Err(error) => {
            eprintln!("typy: {} did not start: {error}", path.display());
            NOT_STARTED
        }
    }
}

/// Runs the driver for `request`, writes each diagnostic to standard error, and returns
/// how the run ended.
fn report(request: &Request) -> Status {
    let outcome = typy_driver::run(request);
    let path = request.source().display().to_string();
    for diagnostic in outcome.diagnostics() {
        eprintln!("{}", render(diagnostic, &path, outcome.text()));
    }
    outcome.status()
}
