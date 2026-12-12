//! The conformance suite: every program of `programs/` against CPython, against the
//! memory figures committed beside it, and against this machine's figures in
//! `build/conformance/figures` (ADR-0048); and the requirements of 0.5 that lack a
//! program, written to `build/conformance/requirements.txt` (NFR-18).

mod support;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use typy_conformance::{check_all, discover, planned, read, uncovered};

#[test]
fn every_program_runs_as_cpython_runs_it_at_its_recorded_cost() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("programs");
    let only = env::var("TYPY_CONFORMANCE_ONLY").unwrap_or_default();
    let paths = chosen(discover(&folder), &folder, &only);
    let programs = read(&paths).unwrap_or_else(|problems| panic!("{}", problems.join("\n")));
    let record = env::var_os("TYPY_CONFORMANCE_RECORD").is_some();
    let machine = support::root().join("build/conformance/figures");
    let problems = check_all(&programs, &support::settings(&folder, &machine, record));
    let requirements = planned(&support::root().join("docs/internal/requirements"), "0.5");
    let report = support::root().join("build/conformance");
    fs::create_dir_all(&report).expect("the report's folder");
    // The requirements a program covers are counted over the whole suite alone.
    if only.is_empty() {
        let mut lacking = uncovered(&requirements, &programs).join("\n");
        lacking.push('\n');
        fs::write(report.join("requirements.txt"), lacking).expect("the report");
    }
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}

/// Returns the programs of `paths`, under `folder`, that `only` names, a list of paths
/// or of their starts, relative to `folder` and separated by commas; every program when
/// `only` is empty.
fn chosen(paths: Vec<PathBuf>, folder: &Path, only: &str) -> Vec<PathBuf> {
    let wanted: Vec<&str> = only
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect();
    if wanted.is_empty() {
        return paths;
    }
    paths
        .into_iter()
        .filter(|path| {
            let relative = path.strip_prefix(folder).unwrap_or(path).to_string_lossy();
            wanted.iter().any(|name| relative.starts_with(name))
        })
        .collect()
}
