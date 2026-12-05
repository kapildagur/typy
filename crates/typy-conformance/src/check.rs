//! The check of one program: a run program against CPython and its recorded figures in
//! every mode, a refused one against the code it expects.

#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use typy_diagnostics::render;
use typy_driver::{Mode, Outcome, Request, Stage, Status};

use crate::figures::Figures;
use crate::measure::{self, Ran};
use crate::program::{Expect, Program};

/// The modes each program is built in, with the name its figures carry.
const MODES: [(Mode, &str); 3] = [
    (Mode::Debug, "debug"),
    (Mode::Release, "release"),
    (Mode::ReleaseSmall, "release-small"),
];

/// Where the suite finds its tools and its homes, and whether it records figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// The CPython the programs are compared with.
    pub python: OsString,
    /// The TyPy home whose runtime programs normally link.
    pub home: PathBuf,
    /// The TyPy home whose runtime, built with `leak-check`, counts and reports.
    pub measured_home: PathBuf,
    /// Whether the figures beside each program are written rather than checked.
    pub record: bool,
}

/// Returns a line for each way `program` fails what its first lines expect.
#[must_use]
pub fn check(program: &Program, settings: &Settings) -> Vec<String> {
    let problems = match &program.expect {
        Expect::Runs => runs(program, settings),
        Expect::Refused(code) => refused(program, code),
    };
    let path = program.path.display();
    problems
        .into_iter()
        .map(|problem| format!("{path}: {problem}"))
        .collect()
}

/// Checks a program TyPy refuses: `typy check` reports `code`, with status 1.
fn refused(program: &Program, code: &str) -> Vec<String> {
    let outcome = typy_driver::run(&Request::new(&program.path, Stage::Check));
    let codes: Vec<String> = outcome
        .diagnostics()
        .iter()
        .map(|diagnostic| diagnostic.code().to_string())
        .collect();
    if outcome.status() == Status::Failure && codes.iter().any(|given| given == code) {
        return Vec::new();
    }
    vec![format!(
        "is expected to be refused with {code}, and is given {codes:?}{}",
        rendered(program, &outcome)
    )]
}

/// Checks a program that runs, in every mode, and its figures.
fn runs(program: &Program, settings: &Settings) -> Vec<String> {
    let expected = measure::cpython(&settings.python, &program.path);
    let folder = tempfile::tempdir().expect("a folder");
    let mut problems = Vec::new();
    let mut figures = Figures::default();
    let mut memory = Vec::new();
    for (mode, name) in MODES {
        let Some(counted) = mode_checks(
            program,
            settings,
            (mode, name),
            &expected,
            folder.path(),
            &mut figures,
            &mut problems,
        ) else {
            return problems;
        };
        memory.push(counted);
    }
    problems.extend(same_in_every_mode(&memory));
    figures.insert("allocations", memory[0].0);
    figures.insert("peak-heap-bytes", memory[0].1);
    let cpython = if settings.record {
        let source = program.path.as_os_str();
        let count = measure::instructions(&[&settings.python, OsStr::new("-I"), source]);
        figures.insert("cpython-instructions", count);
        fs::write(program.figures_path(), figures.text()).expect("the figures are written");
        count
    } else {
        match recorded(program) {
            Ok(recorded) => {
                problems.extend(figures.compare(&recorded));
                recorded.get("cpython-instructions").unwrap_or(0)
            }
            Err(problem) => {
                problems.push(problem);
                return problems;
            }
        }
    };
    let release = figures.get("release instructions").unwrap_or(0);
    if release >= cpython {
        problems.push(format!(
            "built for release, it executes {release} instructions, and CPython {cpython}"
        ));
    }
    problems
}

/// Builds and runs the program in one mode, adding its figures to `figures` and what
/// fails to `problems`, and returns its allocations and peak heap bytes, or `None` when
/// it does not build.
fn mode_checks(
    program: &Program,
    settings: &Settings,
    (mode, name): (Mode, &str),
    expected: &Ran,
    folder: &Path,
    figures: &mut Figures,
    problems: &mut Vec<String>,
) -> Option<(u64, u64)> {
    let first = folder.join(format!("{name}-first"));
    let second = folder.join(format!("{name}-second"));
    let counting = folder.join(format!("{name}-counting"));
    for (output, home) in [
        (&first, &settings.home),
        (&second, &settings.home),
        (&counting, &settings.measured_home),
    ] {
        let outcome = measure::build(&program.path, mode, output, home);
        if outcome.status() != Status::Success {
            problems.push(format!(
                "{name}: does not build{}",
                rendered(program, &outcome)
            ));
            return None;
        }
    }
    let bytes = fs::read(&first).expect("the program");
    problems.extend(reproduced(
        name,
        &bytes,
        &fs::read(&second).expect("the program"),
    ));
    figures.insert(&format!("{name} size"), bytes.len() as u64);
    problems.extend(differences(name, expected, &measure::run(&first)));
    figures.insert(
        &format!("{name} instructions"),
        measure::instructions(&[first.as_os_str()]),
    );
    let (ran, text) = measure::run_measured(&counting, &folder.join(format!("{name}.figures")));
    problems.extend(differences(&format!("{name} counting"), expected, &ran));
    let counted = Figures::parse(&text).unwrap_or_default();
    figures.insert(
        &format!("{name} peak-rss-kib"),
        counted.get("peak-rss-kib").unwrap_or(0),
    );
    Some((
        counted.get("allocations").unwrap_or(0),
        counted.get("peak-heap-bytes").unwrap_or(0),
    ))
}

/// Returns a line for each way the run `actual` of the build `build` differs from
/// CPython's, `expected`: its exit status, its standard output and its standard error.
fn differences(build: &str, expected: &Ran, actual: &Ran) -> Vec<String> {
    let parts = [
        (
            "exit status",
            format!("{:?}", expected.status),
            format!("{:?}", actual.status),
        ),
        (
            "standard output",
            String::from_utf8_lossy(&expected.stdout).into_owned(),
            String::from_utf8_lossy(&actual.stdout).into_owned(),
        ),
        (
            "standard error",
            String::from_utf8_lossy(&expected.stderr).into_owned(),
            String::from_utf8_lossy(&actual.stderr).into_owned(),
        ),
    ];
    parts
        .into_iter()
        .filter(|(_, cpython, typy)| cpython != typy)
        .map(|(part, cpython, typy)| {
            format!("{build}: its {part} is {typy:?}, and CPython's is {cpython:?}")
        })
        .collect()
}

/// Returns a line when the two builds of a program in the mode `name`, `first` and
/// `second`, are not the same bytes (NFR-11).
fn reproduced(name: &str, first: &[u8], second: &[u8]) -> Option<String> {
    (first != second).then(|| format!("{name}: two builds differ"))
}

/// Returns a line when the allocations and peak heap bytes differ between modes, as a
/// program's memory does not depend on how it is optimised.
fn same_in_every_mode(memory: &[(u64, u64)]) -> Option<String> {
    let first = memory[0];
    memory
        .iter()
        .any(|&counted| counted != first)
        .then(|| format!("its allocations and peak heap bytes differ by mode: {memory:?}"))
}

/// Returns the figures recorded beside `program`, or what is wrong with them.
fn recorded(program: &Program) -> Result<Figures, String> {
    let path = program.figures_path();
    let text = fs::read_to_string(&path).map_err(|_| {
        "has no recorded figures; run `make -C crates/typy-conformance record`".to_owned()
    })?;
    Figures::parse(&text).map_err(|problem| format!("{}: {problem}", path.display()))
}

/// Returns the diagnostics of `outcome`, rendered, each on its own lines after a newline.
fn rendered(program: &Program, outcome: &Outcome) -> String {
    let path = program.path.display().to_string();
    let mut text = String::new();
    for diagnostic in outcome.diagnostics() {
        let _ = write!(text, "\n{}", render(diagnostic, &path, outcome.text()));
    }
    text
}
