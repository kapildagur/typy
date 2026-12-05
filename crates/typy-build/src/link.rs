//! The link of a program: musl's linker driver joins the object file and the runtime's
//! archive into a static program (ADR-0042), written to its path at once.

#[cfg(test)]
mod tests;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

use crate::error::BuildError;
use crate::home::Home;

/// The linker driver of musl, which links a program statically against musl's C library.
const LINKER: &str = "musl-gcc";

/// The names of the object file and of the program in the folder of a link.
const OBJECT: &str = "program.o";
const PROGRAM: &str = "program";

/// Whether a program keeps its symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Symbols {
    /// The program keeps its symbols, which a debugger and a profiler read.
    Keep,
    /// The program drops them, so it is smaller.
    Strip,
}

/// Links `object`, the bytes of an object file, with the runtime's archive of `home` into
/// the program `output`, keeping or dropping its symbols as `symbols` says.
///
/// The link happens in a new folder beside `output`, and the program is then renamed to
/// `output`, which it replaces, so no one sees half a program and a failed link leaves
/// `output` as it was. The linker driver gets `PATH` alone from the environment, so a
/// variable such as `REALGCC` or `LIBRARY_PATH` cannot change the program (CLI-11).
pub fn link(home: &Home, object: &[u8], output: &Path, symbols: Symbols) -> Result<(), BuildError> {
    run(LINKER, home, object, output, symbols)
}

/// Links as `link` does, with the linker driver `linker`.
fn run(
    linker: &str,
    home: &Home,
    object: &[u8],
    output: &Path,
    symbols: Symbols,
) -> Result<(), BuildError> {
    let folder = output.parent().unwrap_or(Path::new(""));
    let scratch = scratch(folder, object).map_err(|source| BuildError::Io {
        path: folder.to_path_buf(),
        source,
    })?;
    let program = scratch.path().join(PROGRAM);
    let arguments = arguments(
        home.runtime(),
        &scratch.path().join(OBJECT),
        &program,
        symbols,
    );
    let outcome = Command::new(linker)
        .args(arguments)
        .env_clear()
        .envs(env::var_os("PATH").map(|path| ("PATH", path)))
        .output()
        .map_err(|source| BuildError::LinkerNotStarted {
            linker: linker.to_owned(),
            source,
        })?;
    if !outcome.status.success() {
        return Err(BuildError::LinkerFailed {
            linker: linker.to_owned(),
            status: outcome.status,
            stderr: String::from_utf8_lossy(&outcome.stderr)
                .trim_end()
                .to_owned(),
        });
    }
    fs::rename(&program, output).map_err(|source| BuildError::Io {
        path: output.to_path_buf(),
        source,
    })
}

/// Returns a new folder in `folder`, removed when it is dropped, that holds `object` as
/// the file `program.o`.
fn scratch(folder: &Path, object: &[u8]) -> std::io::Result<TempDir> {
    tempfile::Builder::new()
        .prefix(".typy-")
        .tempdir_in(folder)
        .and_then(|scratch| fs::write(scratch.path().join(OBJECT), object).map(|()| scratch))
}

/// Returns the arguments of the linker driver: a static program `program` of `object` and
/// the archive `runtime`, without the sections no one uses, and without its symbols when
/// `symbols` says so.
fn arguments(runtime: &Path, object: &Path, program: &Path, symbols: Symbols) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec!["-static".into()];
    if symbols == Symbols::Strip {
        arguments.push("-s".into());
    }
    arguments.extend([
        "-o".into(),
        program.into(),
        object.into(),
        runtime.into(),
        "-Wl,--gc-sections".into(),
    ]);
    arguments
}
