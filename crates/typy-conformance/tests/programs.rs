//! The conformance suite: every program of `programs/` against CPython, against the
//! memory figures committed beside it, and against this machine's figures in
//! `build/conformance/figures` (ADR-0048); and the requirements of 0.5 that lack a
//! program, written to `build/conformance/requirements.txt` (NFR-18).

mod support;

use std::env;
use std::fs;
use std::path::Path;

use typy_conformance::{check_all, discover, planned, read, uncovered};

#[test]
fn every_program_runs_as_cpython_runs_it_at_its_recorded_cost() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("programs");
    let paths = discover(&folder);
    let programs = read(&paths).unwrap_or_else(|problems| panic!("{}", problems.join("\n")));
    let record = env::var_os("TYPY_CONFORMANCE_RECORD").is_some();
    let machine = support::root().join("build/conformance/figures");
    let problems = check_all(&programs, &support::settings(&folder, &machine, record));
    let requirements = planned(&support::root().join("docs/internal/requirements"), "0.5");
    let report = support::root().join("build/conformance");
    fs::create_dir_all(&report).expect("the report's folder");
    let mut lacking = uncovered(&requirements, &programs).join("\n");
    lacking.push('\n');
    fs::write(report.join("requirements.txt"), lacking).expect("the report");
    assert!(problems.is_empty(), "{}", problems.join("\n\n"));
}
