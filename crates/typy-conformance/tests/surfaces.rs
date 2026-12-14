//! The surface of each built-in class (ADR-0050): every member CPython 3.15 gives it, run
//! by a program of the suite or planned with a line CPython runs and TyPy refuses as
//! planned; and each way the check reports a table that is wrong. The count of members
//! each class runs is written to `build/conformance/surfaces.txt`.

mod support;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;
use typy_check::Builtins;
use typy_conformance::{Settings, Surface, check_surface};

/// Returns the folder of the tables.
fn tables() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("surfaces")
}

/// Returns the settings of the suite, with the folder of its programs.
fn settings() -> Settings {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("programs");
    support::settings(
        &programs,
        &support::root().join("build/conformance/figures"),
        false,
    )
}

/// Returns the committed table of `class` with each of `changes` made to its text.
fn changed(class: &str, changes: &[(&str, &str)]) -> String {
    let path = tables().join(format!("{class}.txt"));
    let mut text = fs::read_to_string(path).expect("a table");
    for (from, to) in changes {
        assert!(text.contains(from), "{from}");
        text = text.replace(from, to);
    }
    text
}

/// Returns the problems of the table `text` of `class`, each without the table's path,
/// with the folder that holds the table.
fn problems(class: &str, text: &str) -> (TempDir, Vec<String>) {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join(format!("{class}.txt"));
    fs::write(&path, text).expect("a table");
    let surface = Surface::parse(&path, text).expect("a table");
    let prefix = format!("{}: ", path.display());
    let found = check_surface(&surface, &settings())
        .into_iter()
        .map(|problem| {
            problem
                .strip_prefix(&prefix)
                .expect("the path first")
                .to_owned()
        })
        .collect();
    (folder, found)
}

#[test]
fn every_member_of_each_built_in_class_runs_or_is_planned() {
    let mut paths: Vec<PathBuf> = fs::read_dir(tables())
        .expect("the folder of the tables")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    paths.sort();
    let mut problems = Vec::new();
    let mut report = String::new();
    for path in &paths {
        let text = fs::read_to_string(path).expect("a table");
        let surface = Surface::parse(path, &text).unwrap_or_else(|found| panic!("{found:?}"));
        problems.extend(check_surface(&surface, &settings()));
        let _ = writeln!(
            report,
            "{}: {} of {} members run",
            surface.class,
            surface.running(),
            surface.members.len()
        );
    }
    let folder = support::root().join("build/conformance");
    fs::create_dir_all(&folder).expect("the report's folder");
    fs::write(folder.join("surfaces.txt"), report).expect("the report");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn each_class_the_stub_declares_has_a_table() {
    let listed = Command::new(settings().python)
        .args([
            "-I",
            "-c",
            "import builtins; print(*dir(builtins), sep='\\n')",
        ])
        .output()
        .expect("CPython runs");
    let names = String::from_utf8(listed.stdout).expect("names are text");
    let builtins = Builtins::load().expect("the stub reads");
    let lacking: Vec<&str> = names
        .lines()
        .chain(["NoneType"])
        .filter(|name| builtins.class(name).is_some())
        .filter(|name| !tables().join(format!("{name}.txt")).is_file())
        .collect();
    assert_eq!(lacking, Vec::<&str>::new());
}

#[test]
fn a_member_the_table_lacks_or_adds_is_reported() {
    let text = changed(
        "NoneType",
        &[(
            "__bool__ runs statements/if/truth.py\n",
            "__len__ planned print(hash(1))\n",
        )],
    );
    let (_folder, found) = problems("NoneType", &text);
    assert_eq!(
        found,
        [
            "'__bool__' is a member of NoneType in CPython, and the table lacks it",
            "'__len__' is not a member of NoneType in CPython",
        ]
    );
}

#[test]
fn a_class_cpython_lacks_is_reported_with_its_error() {
    let (_folder, found) = problems("Nothing", "__len__ planned print(hash(1))\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("CPython has no class 'Nothing': "),
        "{found:?}"
    );
    assert!(found[0].ends_with("AttributeError: module 'types' has no attribute 'Nothing'"));
}

#[test]
fn a_member_run_by_no_program_that_runs_is_reported() {
    let text = changed(
        "NoneType",
        &[
            (
                "__repr__ runs values/none/constant.py",
                "__repr__ runs values/none/absent.py",
            ),
            (
                "__str__ runs values/none/constant.py",
                "__str__ runs values/none/where_int_is_expected.py",
            ),
        ],
    );
    let (_folder, found) = problems("NoneType", &text);
    assert_eq!(
        found,
        [
            "'__repr__' runs in values/none/absent.py, which is not a program of the suite \
             that runs",
            "'__str__' runs in values/none/where_int_is_expected.py, which is not a program of \
             the suite that runs",
        ]
    );
}

#[test]
fn a_planned_line_cpython_does_not_run_is_reported_with_its_exception() {
    let text = changed(
        "NoneType",
        &[("print(None.__lt__(None))", "print(sorted(None))")],
    );
    let (_folder, found) = problems("NoneType", &text);
    assert_eq!(
        found,
        [
            "'__lt__': CPython does not run \"print(sorted(None))\": TypeError: 'NoneType' \
             object is not iterable"
        ]
    );
}

#[test]
fn a_planned_line_typy_accepts_or_refuses_otherwise_is_reported() {
    let text = changed(
        "NoneType",
        &[
            ("print(dir(None))", "print(None)"),
            ("print(hash(None))", "print(none)"),
        ],
    );
    let (_folder, found) = problems("NoneType", &text);
    assert_eq!(
        found,
        [
            "'__hash__': CPython does not run \"print(none)\": NameError: name 'none' is not \
             defined",
            "'__dir__': TyPy accepts \"print(None)\"; mark it runs, with a program that runs it",
            "'__hash__': TyPy refuses \"print(none)\" with [\"TY2004\"], where only TY7000 is \
             planned",
        ]
    );
}

#[test]
fn a_method_the_stub_declares_and_no_program_runs_is_reported() {
    let text = changed(
        "int",
        &[(
            "__add__ runs expressions/addition/inline.py",
            "__add__ planned print(7 + 3)",
        )],
    );
    let (_folder, found) = problems("int", &text);
    assert_eq!(
        found,
        [
            "'__add__' is declared by the stub, so a program of the suite runs it",
            "'__add__': TyPy accepts \"print(7 + 3)\"; mark it runs, with a program that runs it",
        ]
    );
}

#[test]
fn a_refused_line_given_another_code_is_reported() {
    let text = changed(
        "bool",
        &[(
            "__invert__ refused TY2002 print(~True)",
            "__invert__ refused TY2001 print(~True)",
        )],
    );
    let (_folder, found) = problems("bool", &text);
    assert_eq!(
        found,
        [
            "'__invert__': TyPy refuses \"print(~True)\" with [\"TY2002\"], where only TY2001 \
          is given"
        ]
    );
}
