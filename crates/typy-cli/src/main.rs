//! `typy`, the command that builds, runs and checks typed Python programs (CLI-01 to
//! CLI-06).

mod args;
mod commands;

use std::env;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches};

use crate::args::Cli;

fn main() -> ExitCode {
    let colour = args::colour(
        io::stdout().is_terminal(),
        io::stderr().is_terminal(),
        env::var_os("NO_COLOR"),
    );
    let parsed = Cli::command()
        .color(colour)
        .try_get_matches()
        .and_then(|matches| Cli::from_arg_matches(&matches));
    let code = match parsed {
        Ok(cli) => commands::run(&cli.command),
        Err(error) => {
            // Help and the version go to standard output with status 0, and a wrong use
            // to standard error with status 2.
            let _ = error.print();
            u8::try_from(error.exit_code()).unwrap_or(2)
        }
    };
    ExitCode::from(code)
}
