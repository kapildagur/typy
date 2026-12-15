//! What a run of the compiler is asked for: the source, the stage to stop after, the
//! mode, and where to write what the stage makes.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use typy_codegen::Mode;

/// The phase a run stops after, and what it writes (CLI-01, CLI-03, CLI-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    /// Checking: every diagnostic, and nothing written.
    Check,
    /// The tokens, as text.
    Tokens,
    /// The syntax tree, as text.
    Ast,
    /// The typed tree, as text.
    TypedAst,
    /// TyIR, as text.
    Tyir,
    /// LLVM IR, as text.
    LlvmIr,
    /// The assembly, as text.
    Assembly,
    /// The object file.
    Object,
    /// The program, linked with the runtime.
    Program,
}

impl Stage {
    /// Returns what the stage adds to the name of the source, less `.py`, to name what it
    /// writes, such as `.ll`; nothing for a program, and `None` for checking, which
    /// writes nothing.
    #[must_use]
    pub const fn suffix(self) -> Option<&'static str> {
        match self {
            Self::Check => None,
            Self::Tokens => Some(".tokens"),
            Self::Ast => Some(".ast"),
            Self::TypedAst => Some(".typed-ast"),
            Self::Tyir => Some(".tyir"),
            Self::LlvmIr => Some(".ll"),
            Self::Assembly => Some(".s"),
            Self::Object => Some(".o"),
            Self::Program => Some(""),
        }
    }
}

/// A run of the compiler: a source, a stage, a mode, and the paths of the output and of
/// the TyPy home when they are given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    source: PathBuf,
    stage: Stage,
    mode: Mode,
    output: Option<PathBuf>,
    home: Option<PathBuf>,
}

impl Request {
    /// Returns the request to run `source` up to `stage`, in the mode `Debug`.
    #[must_use]
    pub fn new(source: &Path, stage: Stage) -> Self {
        Self {
            source: source.to_path_buf(),
            stage,
            mode: Mode::Debug,
            output: None,
            home: None,
        }
    }

    /// Returns the request in `mode`.
    #[must_use]
    pub fn with_mode(self, mode: Mode) -> Self {
        Self { mode, ..self }
    }

    /// Returns the request writing what its stage makes to `output`.
    #[must_use]
    pub fn with_output(self, output: &Path) -> Self {
        Self {
            output: Some(output.to_path_buf()),
            ..self
        }
    }

    /// Returns the request linking with the runtime of the TyPy home at `home`, rather
    /// than the home `typy_build::Home::locate` finds.
    #[must_use]
    pub fn with_home(self, home: &Path) -> Self {
        Self {
            home: Some(home.to_path_buf()),
            ..self
        }
    }

    /// Returns the path of the source.
    #[must_use]
    pub fn source(&self) -> &Path {
        &self.source
    }

    /// Returns the stage the run stops after.
    #[must_use]
    pub const fn stage(&self) -> Stage {
        self.stage
    }

    /// Returns the mode.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// Returns the path of the TyPy home, when the request gives one.
    #[must_use]
    pub fn home(&self) -> Option<&Path> {
        self.home.as_deref()
    }

    /// Returns the path the run writes to: the one given, or else the name of the source
    /// less `.py`, with the stage's suffix, in the current folder; `None` for checking.
    #[must_use]
    pub fn output(&self) -> Option<PathBuf> {
        let suffix = self.stage.suffix()?;
        if let Some(output) = &self.output {
            return Some(output.clone());
        }
        let mut name = OsString::from(self.source.file_stem().unwrap_or_default());
        name.push(suffix);
        Some(PathBuf::from(name))
    }
}
