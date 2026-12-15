//! The conformance suite of TyPy: each program of `programs/` built in every mode and
//! checked against CPython 3.15 for its behaviour, and against the figures recorded beside
//! it for its memory, its instructions and its size (ADR-0046); and the surface of each
//! built-in class, every member CPython gives it, run by a program or planned (ADR-0050);
//! and each requirement of the release, tested by a program or credited (ADR-0058).
//!
//! The suite is the crate's tests; this library holds what they run, and its API serves
//! them alone.

mod check;
mod credits;
mod figures;
mod measure;
mod program;
mod requirements;
mod reused;
mod surface;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub use check::{Settings, check};
pub use credits::{Credit, check_credits, parse_credits};
pub use figures::Figures;
pub use measure::interpreter;
pub use program::{Expect, Program, discover};
pub use requirements::{planned, uncovered};
pub use surface::{Member, Surface, Usage, check_surface};

/// Returns each program of `paths` read, or a line for each whose first lines are wrong.
///
/// # Panics
///
/// Panics when a program cannot be read, which fails the suite with the reason.
pub fn read(paths: &[PathBuf]) -> Result<Vec<Program>, Vec<String>> {
    let mut programs = Vec::new();
    let mut problems = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(path).expect("a program");
        match Program::parse(path, &text) {
            Ok(program) => programs.push(program),
            Err(problem) => problems.push(problem),
        }
    }
    if problems.is_empty() {
        Ok(programs)
    } else {
        Err(problems)
    }
}

/// Returns a line for each way each of `programs` fails, checking them on as many
/// threads as the machine runs at once, in the order of `programs`.
///
/// # Panics
///
/// Panics when a check panics, as a tool it runs is missing, which fails the suite.
#[must_use]
pub fn check_all(programs: &[Program], settings: &Settings) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let found = Mutex::new(Vec::new());
    let workers = thread::available_parallelism().map_or(1, usize::from);
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(program) = programs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let problems = check(program, settings);
                    found
                        .lock()
                        .expect("no worker panics")
                        .push((program.path.clone(), problems));
                }
            });
        }
    });
    let mut found = found.into_inner().expect("no worker panics");
    found.sort();
    found
        .into_iter()
        .flat_map(|(_, problems)| problems)
        .collect()
}
