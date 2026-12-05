//! The errors of a build: each says what was wrong and names the path or the tool.

#[cfg(test)]
mod tests;

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;

/// What stops a program from being linked.
#[derive(Debug)]
pub enum BuildError {
    /// The path of the running executable is unknown, so the home beside it is too.
    Executable(io::Error),
    /// The home holds no runtime archive for the target.
    MissingRuntime {
        /// The archive's path.
        archive: PathBuf,
    },
    /// The linker driver did not start, most often because it is not installed.
    LinkerNotStarted {
        /// The linker driver's name.
        linker: String,
        /// Why it did not start.
        source: io::Error,
    },
    /// The linker driver failed.
    LinkerFailed {
        /// The linker driver's name.
        linker: String,
        /// The status it exited with.
        status: ExitStatus,
        /// What it wrote to standard error.
        stderr: String,
    },
    /// A folder or a file could not be made, written or renamed.
    Io {
        /// The folder or the file.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
}

/// Writes the error as one sentence, naming the path or the tool, then how to fix it.
impl fmt::Display for BuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Executable(source) => write!(
                formatter,
                "the path of the running typy is unknown, so its home is too: {source}; \
                 set TYPY_HOME to the folder TyPy is installed in"
            ),
            Self::MissingRuntime { archive } => write!(
                formatter,
                "the runtime archive {} is missing; set TYPY_HOME to the folder TyPy is \
                 installed in",
                archive.display()
            ),
            Self::LinkerNotStarted { linker, source } => write!(
                formatter,
                "the linker driver {linker} did not start: {source}; install musl's tools, \
                 such as Debian's musl-tools"
            ),
            Self::LinkerFailed {
                linker,
                status,
                stderr,
            } => write!(
                formatter,
                "the linker driver {linker} failed with {status}:\n{stderr}"
            ),
            Self::Io { path, source } => write!(formatter, "{}: {source}", path.display()),
        }
    }
}

/// Gives the error of the system an error wraps, if it wraps one.
impl Error for BuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Executable(source)
            | Self::LinkerNotStarted { source, .. }
            | Self::Io { source, .. } => Some(source),
            Self::MissingRuntime { .. } | Self::LinkerFailed { .. } => None,
        }
    }
}
