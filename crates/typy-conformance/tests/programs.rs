//! The conformance suite: every program of `programs/` against CPython, against the
//! memory figures committed beside it, and against this machine's figures in
//! `build/conformance/figures` (ADR-0048); the credits of `credits.txt` (ADR-0058); and
//! the requirements of 0.5 that lack a program or a credit, written to
//! `build/conformance/requirements.txt`, each of which fails it (NFR-18).

mod support;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use typy_conformance::{
    check_all, check_credits, discover, parse_credits, planned, read, uncovered,
};

#[test]
fn every_program_runs_as_cpython_runs_it_at_its_recorded_cost() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("programs");
    let only = env::var("TYPY_CONFORMANCE_ONLY").unwrap_or_default();
    let paths = chosen(discover(&folder), &folder, &only);
    let programs = read(&paths).unwrap_or_else(|problems| panic!("{}", problems.join("\n")));
    let record = env::var_os("TYPY_CONFORMANCE_RECORD").is_some();
    let machine = support::root().join("build/conformance/figures");
    let mut problems = check_all(&programs, &support::settings(&folder, &machine, record));
    let requirements = planned(&support::root().join("docs/internal/requirements"), "0.5");
    let credits = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("credits.txt"))
        .expect("the credits");
    let credits =
        parse_credits(&credits).unwrap_or_else(|problems| panic!("{}", problems.join("\n")));
    let report = support::root().join("build/conformance");
    fs::create_dir_all(&report).expect("the report's folder");
    // The requirements a program covers are counted over the whole suite alone.
    if only.is_empty() {
        problems.extend(check_credits(
            &credits,
            &requirements,
            &programs,
            &support::root(),
        ));
        let lacking = uncovered(&requirements, &programs, &credits);
        let mut text = lacking.join("\n");
        text.push('\n');
        fs::write(report.join("requirements.txt"), text).expect("the report");
        problems.extend(lacking);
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
