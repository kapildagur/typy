use std::fs;
use std::path::PathBuf;

use super::{is_id, of_release, planned, uncovered};
use crate::program::{Expect, Program};

const TABLE: &str = "\
.. list-table::

   * - ID
     - Requirement
     - Priority
     - Release
   * - EXP-01
     - Expressions shall evaluate in order.
     - M
     - 0.5
   * - EXP-30
     - Later.
     - S
     - 0.7
   * - NFR-42
     - A figure shall hold.
     - The conformance suite
     - M
     - 0.5
";

#[test]
fn the_requirements_of_a_release_are_the_rows_whose_last_cell_names_it() {
    assert_eq!(of_release(TABLE, "0.5"), ["EXP-01", "NFR-42"]);
    assert_eq!(of_release(TABLE, "0.7"), ["EXP-30"]);
}

#[test]
fn an_id_is_capitals_a_hyphen_and_digits() {
    for (cell, id) in [
        ("EXP-01", true),
        ("ID", false),
        ("-01", false),
        ("EXP-", false),
        ("Exp-01", false),
        ("EXP-0a", false),
    ] {
        assert_eq!(is_id(cell), id, "{cell}");
    }
}

#[test]
fn the_pages_of_section_4_are_read_but_not_the_index_or_the_appendix_of_typy_lang() {
    let folder = tempfile::tempdir().expect("a folder");
    fs::write(folder.path().join("expressions.rst"), TABLE).expect("a page");
    fs::write(
        folder.path().join("typy-lang.rst"),
        TABLE.replace("EXP-01", "LEX-99"),
    )
    .expect("a page");
    fs::write(
        folder.path().join("index.rst"),
        TABLE.replace("EXP-01", "NFR-98"),
    )
    .expect("a page");
    fs::write(folder.path().join("notes.txt"), TABLE).expect("a file");
    assert_eq!(planned(folder.path(), "0.5"), ["EXP-01", "NFR-42"]);
}

#[test]
fn a_requirement_lacking_a_run_or_a_refused_program_is_listed() {
    let program = |requirement: &str, expect: Expect| Program {
        path: PathBuf::from("p.py"),
        requirements: vec![requirement.to_owned()],
        expect,
    };
    let programs = [
        program("EXP-01", Expect::Runs),
        program("EXP-01", Expect::Refused("TY2002".to_owned())),
        program("EXP-02", Expect::Runs),
    ];
    let requirements = ["EXP-01", "EXP-02", "EXP-03"].map(str::to_owned);
    assert_eq!(
        uncovered(&requirements, &programs),
        [
            "EXP-02: no refused program",
            "EXP-03: no run program",
            "EXP-03: no refused program"
        ]
    );
}
