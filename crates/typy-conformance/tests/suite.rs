//! The suite's own behaviour, on programs written for each test: what it records, and
//! each way it reports a program that fails.

mod support;

use std::fs;

use std::path::{Path, PathBuf};
use tempfile::TempDir;

use typy_conformance::{Figures, Program, Settings, check, read};

/// Returns a new folder holding the program `text`, named `program.py`, and the program.
fn program(text: &str) -> (TempDir, Program) {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("program.py");
    fs::write(&path, text).expect("a program");
    let program = Program::parse(&path, text).expect("a program's first lines");
    (folder, program)
}

/// Returns the settings of the suite for `program`, with this machine's figures in the
/// folder `machine` beside it.
fn settings(program: &Program, record: bool) -> Settings {
    let folder = program.path.parent().expect("a folder");
    support::settings(folder, &folder.join("machine"), record)
}

/// Returns the path of this machine's figures of `program`.
fn machine(program: &Program) -> PathBuf {
    settings(program, false).machine_figures(program)
}

/// Returns the problems of `program`, each without the program's path.
fn problems(program: &Program, record: bool) -> Vec<String> {
    let prefix = format!("{}: ", program.path.display());
    check(program, &settings(program, record))
        .into_iter()
        .map(|problem| {
            problem
                .strip_prefix(&prefix)
                .expect("the path first")
                .to_owned()
        })
        .collect()
}

/// Replaces the figure `name` recorded in the file `path` with `value`.
fn rerecord(path: &Path, name: &str, value: u64) {
    let mut figures = Figures::parse(&fs::read_to_string(path).expect("figures")).expect("figures");
    figures.insert(name, value);
    fs::write(path, figures.text()).expect("figures");
}

const SUM: &str = "# requirement: EXP-02\n# expect: runs\nprint(1 + 2)\n";

#[test]
fn a_program_that_runs_is_recorded_and_then_accepted() {
    let (_folder, program) = program(SUM);
    assert_eq!(problems(&program, true), Vec::<String>::new());
    let committed = Figures::parse(&fs::read_to_string(program.figures_path()).expect("figures"))
        .expect("figures");
    let mut memory = Figures::default();
    memory.insert("allocations", 0);
    memory.insert("peak-heap-bytes", 0);
    assert_eq!(committed, memory);
    let local =
        Figures::parse(&fs::read_to_string(machine(&program)).expect("figures")).expect("figures");
    for name in [
        "cpython-instructions",
        "release instructions",
        "release-small size",
        "debug peak-rss-kib",
    ] {
        assert!(local.get(name).is_some(), "{name}");
    }
    assert_eq!(local.get("allocations"), None);
    assert_eq!(problems(&program, false), Vec::<String>::new());
}

#[test]
fn the_first_run_on_a_machine_records_its_figures() {
    let (_folder, program) = program(SUM);
    assert_eq!(problems(&program, true), Vec::<String>::new());
    fs::remove_file(machine(&program)).expect("the machine's figures");
    assert_eq!(problems(&program, false), Vec::<String>::new());
    assert!(machine(&program).is_file());
}

#[test]
fn a_machine_figure_that_moved_or_cannot_be_read_is_reported() {
    let (_folder, program) = program(SUM);
    assert_eq!(problems(&program, true), Vec::<String>::new());
    rerecord(&machine(&program), "release-small size", 1);
    let found = problems(&program, false);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("release-small size is "), "{found:?}");
    assert!(found[0].ends_with(", and 1 is recorded"), "{found:?}");
    fs::write(machine(&program), "size\n").expect("figures");
    assert_eq!(
        problems(&program, false),
        [format!(
            "{}: \"size\" is not a name and a number",
            machine(&program).display()
        )]
    );
}

#[test]
fn a_program_without_recorded_figures_is_reported() {
    let (_folder, program) = program(SUM);
    assert_eq!(
        problems(&program, false),
        ["has no recorded figures; run `make -C crates/typy-conformance record`"]
    );
}

#[test]
fn figures_that_cannot_be_read_are_reported_with_their_path() {
    let (_folder, program) = program(SUM);
    fs::write(program.figures_path(), "allocations none\n").expect("figures");
    assert_eq!(
        problems(&program, false),
        [format!(
            "{}: \"allocations none\" is not a name and a number",
            program.figures_path().display()
        )]
    );
}

#[test]
fn a_figure_that_moved_is_reported_with_the_one_recorded() {
    let (_folder, program) = program(SUM);
    assert_eq!(problems(&program, true), Vec::<String>::new());
    rerecord(&program.figures_path(), "allocations", 9);
    assert_eq!(
        problems(&program, false),
        ["allocations is 0, and 9 is recorded"]
    );
}

#[test]
fn a_program_that_does_not_build_is_reported_with_its_diagnostics() {
    let (_folder, program) = program("# requirement: TYP-12\n# expect: runs\nprint(total)\n");
    let found = problems(&program, false);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("debug: does not build\nerror[TY2004]: name 'total' is not defined\n"),
        "{found:?}"
    );
}

#[test]
fn a_refused_program_passes_with_its_code_and_fails_with_another() {
    let text = "# requirement: TYP-12\n# expect: refused TY2004\nprint(total)\n";
    let (_folder, refused) = program(text);
    assert_eq!(problems(&refused, false), Vec::<String>::new());
    let (_other, wrong) = program(&text.replace("TY2004", "TY2001"));
    let found = problems(&wrong, false);
    assert!(
        found[0].starts_with(
            "is expected to be refused with TY2001, and is given [\"TY2004\"]\nerror[TY2004]"
        ),
        "{found:?}"
    );
    let (_runs, runs) = program("# requirement: EXP-02\n# expect: refused TY2004\nprint(1 + 2)\n");
    assert_eq!(
        problems(&runs, false),
        ["is expected to be refused with TY2004, and is given []"]
    );
}

#[test]
fn a_program_whose_first_lines_are_wrong_is_reported_and_the_others_read() {
    let (_folder, good) = program(SUM);
    let bad = good.path.with_file_name("bad.py");
    fs::write(&bad, "# expect: runs\nprint(1)\n").expect("a program");
    assert_eq!(
        read(&[good.path.clone(), bad.clone()]),
        Err(vec![format!(
            "{}: the first lines give no requirement or no expect",
            bad.display()
        )])
    );
    assert_eq!(read(std::slice::from_ref(&good.path)), Ok(vec![good]));
}
