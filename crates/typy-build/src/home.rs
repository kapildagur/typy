//! The TyPy home: the folder TyPy is installed in, which holds the runtime's archive for
//! each target (the back end's design, section 5).

#[cfg(test)]
mod tests;

use std::env;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use crate::error::BuildError;

/// The target a program is built for: the host, x86-64 Linux with musl (ADR-0042).
const TARGET: &str = "x86_64-unknown-linux-musl";

/// The folder TyPy is installed in, with the runtime's archive for the host's target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home {
    root: PathBuf,
    runtime: PathBuf,
}

impl Home {
    /// Returns the home at `root`, which holds the runtime's archive in
    /// `lib/typy/x86_64-unknown-linux-musl/libtypy_runtime.a`.
    pub fn at(root: &Path) -> Result<Self, BuildError> {
        let runtime = root.join("lib/typy").join(TARGET).join("libtypy_runtime.a");
        if !runtime.is_file() {
            return Err(BuildError::MissingRuntime { archive: runtime });
        }
        Ok(Self {
            root: root.to_path_buf(),
            runtime,
        })
    }

    /// Returns the home of the running `typy`: the folder `TYPY_HOME` names when it is
    /// set and not empty (CLI-11), else the folder above the one that holds `typy`, as
    /// `/usr/local` holds `/usr/local/bin/typy`.
    pub fn locate() -> Result<Self, BuildError> {
        root(env::var_os("TYPY_HOME"), env::current_exe()).and_then(|root| Self::at(&root))
    }

    /// Returns the folder of the home.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the path of the runtime's archive for the host's target.
    #[must_use]
    pub fn runtime(&self) -> &Path {
        &self.runtime
    }
}

/// Returns the root of the home from the value of `TYPY_HOME` and the path of the running
/// executable; the folder above the root, `/`, is the root itself.
fn root(
    variable: Option<OsString>,
    executable: io::Result<PathBuf>,
) -> Result<PathBuf, BuildError> {
    match variable {
        Some(home) if !home.is_empty() => Ok(PathBuf::from(home)),
        _ => {
            let executable = executable.map_err(BuildError::Executable)?;
            let root = executable.ancestors().nth(2).unwrap_or(Path::new("/"));
            Ok(root.to_path_buf())
        }
    }
}
