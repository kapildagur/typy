//! The check of one program: a run program against CPython and its recorded figures in
//! every mode, a refused one against the code it expects.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use typy_diagnostics::render;
use typy_driver::{Mode, Outcome, Request, Stage, Status};

use crate::figures::Figures;
use crate::measure::{self, Ran};
use crate::program::{Expect, Program};
use crate::reused;

/// The runs of a program's counting build whose least peak resident memory is its figure
/// (ADR-0056).
const PEAK_RUNS: usize = 3;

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
    /// What names that CPython exactly, as `interpreter` gives it, so its counts are
    /// reused only while it is the same (ADR-0054).
    pub interpreter: String,
    /// The TyPy home whose runtime programs normally link.
    pub home: PathBuf,
    /// The TyPy home whose runtime, built with `leak-check`, counts and reports.
    pub measured_home: PathBuf,
    /// The folder of the programs.
    pub programs: PathBuf,
    /// The folder of this machine's figures, one file for each program at the program's
    /// place under `programs` (ADR-0048).
    pub machine: PathBuf,
    /// Whether the figures are written rather than checked.
    pub record: bool,
}

impl Settings {
    /// Returns the path of this machine's figures of `program`.
    ///
    /// # Panics
    ///
    /// Panics when the program lies outside the folder of the programs.
    #[must_use]
    pub fn machine_figures(&self, program: &Program) -> PathBuf {
        let place = program
            .path
            .strip_prefix(&self.programs)
            .expect("a program lies in the folder of the programs");
        self.machine.join(place).with_extension("figures")
    }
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
    let mut expected = measure::cpython(&settings.python, &program.path);
    expected.stderr = without_source_lines(&expected.stderr);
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
    let kept = settings.machine_figures(program).with_extension("cpython");
    let interpreter = (settings.python.as_os_str(), settings.interpreter.as_str());
    let cpython = reused::cpython_instructions(program, interpreter, &kept);
    figures.insert("cpython-instructions", cpython);
    let release = figures.get("release instructions").unwrap_or(0);
    problems.extend(faster_than_cpython(release, cpython));
    let machine = settings.machine_figures(program);
    if settings.record {
        write(&program.figures_path(), &figures.memory());
        write(&machine, &figures.machine());
        return problems;
    }
    match recorded(&program.figures_path()) {
        Ok(recorded) => problems.extend(figures.memory().compare(&recorded)),
        Err(problem) => problems.push(problem),
    }
    problems.extend(baseline(&machine, &figures.machine()));
    problems
}

/// Returns a line when a program built for release executes `release` instructions, not
/// fewer than CPython's `cpython` (NFR-43).
fn faster_than_cpython(release: u64, cpython: u64) -> Option<String> {
    (release >= cpython).then(|| {
        format!("built for release, it executes {release} instructions, and CPython {cpython}")
    })
}

/// Returns a line for each figure of `measured` the machine's baseline at `path` does not
/// match, or writes the baseline when this machine has none yet, as on its first run.
fn baseline(path: &Path, measured: &Figures) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else {
        write(path, measured);
        return Vec::new();
    };
    match Figures::parse(&text) {
        Ok(recorded) => measured.compare(&recorded),
        Err(problem) => vec![format!("{}: {problem}", path.display())],
    }
}

/// Writes `figures` to the file `path`, making its folder.
fn write(path: &Path, figures: &Figures) {
    fs::create_dir_all(path.parent().expect("a file's folder")).expect("the folder of the figures");
    fs::write(path, figures.text()).expect("the figures are written");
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
    let written = folder.join(format!("{name}.figures"));
    let (ran, text) = measure::run_measured(&counting, &written);
    problems.extend(differences(&format!("{name} counting"), expected, &ran));
    let counted = Figures::parse(&text).unwrap_or_default();
    // Where the stack and the mappings fall adds pages to a run at random and never takes
    // them, so the least peak of a few runs holds steady where one run's does not.
    let peak = (1..PEAK_RUNS)
        .map(|_| peak_of(&measure::run_measured(&counting, &written).1))
        .fold(peak_of(&text), u64::min);
    figures.insert(&format!("{name} peak-rss-kib"), peak);
    Some((
        counted.get("allocations").unwrap_or(0),
        counted.get("peak-heap-bytes").unwrap_or(0),
    ))
}

/// Returns the peak resident memory the counting runtime wrote in `text`, 0 when it wrote
/// none, which no recorded figure matches.
fn peak_of(text: &str) -> u64 {
    Figures::parse(text)
        .unwrap_or_default()
        .get("peak-rss-kib")
        .unwrap_or(0)
}

/// Returns CPython's standard error `stderr` without the lines its traceback quotes from
/// the source and the markers under them, each indented four spaces, which a compiled
/// program, without its source, leaves out (EXC-24); what comes before the traceback,
/// such as a warning, stays as it is.
pub(crate) fn without_source_lines(stderr: &[u8]) -> Vec<u8> {
    let mut traceback = false;
    stderr
        .split_inclusive(|&byte| byte == b'\n')
        .filter(|line| {
            traceback |= *line == b"Traceback (most recent call last):\n";
            !(traceback && line.starts_with(b"    "))
        })
        .flatten()
        .copied()
        .collect()
}

/// Returns `stderr` with the count of each `[Previous line repeated N more times]` written
/// `N`, when it ends in `RecursionError`: CPython stops a recursion at 1,000 frames and a
/// compiled program when its stack runs out, which STD-06 leaves free, so the count of a
/// run of one place differs while every line of the traceback is the same.
pub(crate) fn without_recursion_depth(stderr: &[u8]) -> Vec<u8> {
    if !stderr.ends_with(b"RecursionError: maximum recursion depth exceeded\n") {
        return stderr.to_vec();
    }
    stderr
        .split_inclusive(|&byte| byte == b'\n')
        .flat_map(
            |line| match line.strip_prefix(b"  [Previous line repeated ") {
                Some(_) => b"  [Previous line repeated N more times]\n".to_vec(),
                None => line.to_vec(),
            },
        )
        .collect()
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
            String::from_utf8_lossy(&without_recursion_depth(&expected.stderr)).into_owned(),
            String::from_utf8_lossy(&without_recursion_depth(&actual.stderr)).into_owned(),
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

/// Returns the memory figures committed at `path`, beside a program, or what is wrong
/// with them.
fn recorded(path: &Path) -> Result<Figures, String> {
    let text = fs::read_to_string(path).map_err(|_| {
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
