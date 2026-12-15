//! The arguments of the `typy` command, parsed with clap (ADR-0044).

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Args, ColorChoice, Parser, Subcommand, ValueEnum};
use typy_driver::{Mode, Stage};

/// TyPy, an ahead-of-time compiler for typed Python.
#[derive(Debug, Parser)]
#[command(name = "typy", version, propagate_version = true)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// What `typy` is asked to do.
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Build a program, or write the form one stage of the compiler gives it.
    Build(Build),
    /// Build a program in a temporary folder and run it.
    Run(Run),
    /// Report every diagnostic of a program without generating code.
    Check(Check),
}

/// The arguments of `typy build`.
#[derive(Debug, Args)]
pub(crate) struct Build {
    /// The source, a file whose name ends with .py.
    pub(crate) file: PathBuf,
    /// Where to write; by default the source's name without .py, with the stage's
    /// suffix, in the current folder.
    #[arg(short, long, value_name = "PATH")]
    pub(crate) output: Option<PathBuf>,
    /// Write the form of this stage instead of the program.
    #[arg(long, value_name = "STAGE")]
    pub(crate) emit: Option<Emit>,
    #[command(flatten)]
    pub(crate) mode: Modes,
}

/// The arguments of `typy run`.
#[derive(Debug, Args)]
pub(crate) struct Run {
    /// The source, a file whose name ends with .py.
    pub(crate) file: PathBuf,
    #[command(flatten)]
    pub(crate) mode: Modes,
    /// The arguments the program is started with, after --.
    #[arg(last = true, value_name = "ARGS")]
    pub(crate) arguments: Vec<OsString>,
}

/// The arguments of `typy check`.
#[derive(Debug, Args)]
pub(crate) struct Check {
    /// The source, a file whose name ends with .py.
    pub(crate) file: PathBuf,
}

/// The mode of a build (CLI-05); debug, without optimisation, unless one is given.
#[derive(Debug, Args)]
pub(crate) struct Modes {
    /// Optimise for speed, as -O2.
    #[arg(long, conflicts_with = "release_small")]
    release: bool,
    /// Optimise for size, as -Oz, and drop the program's symbols.
    #[arg(long)]
    release_small: bool,
}

impl Modes {
    /// Returns the mode the flags give.
    pub(crate) const fn mode(&self) -> Mode {
        match (self.release, self.release_small) {
            (true, _) => Mode::Release,
            (false, true) => Mode::ReleaseSmall,
            (false, false) => Mode::Debug,
        }
    }
}

/// A stage whose form `--emit` writes (CLI-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Emit {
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
    Asm,
    /// The object file.
    Obj,
}

impl Emit {
    /// Returns the driver's stage.
    pub(crate) const fn stage(self) -> Stage {
        match self {
            Self::Tokens => Stage::Tokens,
            Self::Ast => Stage::Ast,
            Self::TypedAst => Stage::TypedAst,
            Self::Tyir => Stage::Tyir,
            Self::LlvmIr => Stage::LlvmIr,
            Self::Asm => Stage::Assembly,
            Self::Obj => Stage::Object,
        }
    }
}

/// Returns whether help and usage errors are coloured: when standard output and
/// standard error are both terminals, so no escape reaches a pipe, and `NO_COLOR` is
/// unset or empty. clap reads no variable itself (CLI-11).
pub(crate) fn colour(
    output_is_terminal: bool,
    errors_are_terminal: bool,
    no_color: Option<OsString>,
) -> ColorChoice {
    let wanted = no_color.is_none_or(|value| value.is_empty());
    if output_is_terminal && errors_are_terminal && wanted {
        ColorChoice::Always
    } else {
        ColorChoice::Never
    }
}
