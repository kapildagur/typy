use std::fs;
use std::path::PathBuf;

use super::{Credit, check_credits, parse_credits};
use crate::program::{Expect, Program};

fn test(path: &str, name: &str) -> Credit {
    Credit::Test {
        path: path.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn each_line_is_a_credit_and_empty_lines_and_comments_are_skipped() {
    let text = "# The credits.\n\nDAT-02 runs-only\nCLI-01 test a/b.rs::builds\n\
                CLI-01 test a/b.rs::refuses\n";
    assert_eq!(
        parse_credits(text),
        Ok(vec![
            ("DAT-02".to_owned(), Credit::RunsOnly),
            ("CLI-01".to_owned(), test("a/b.rs", "builds")),
            ("CLI-01".to_owned(), test("a/b.rs", "refuses")),
        ])
    );
}

#[test]
fn a_line_that_is_not_a_credit_is_named_with_its_number() {
    for line in [
        "DAT-02",
        "DAT-02 runs",
        "CLI-01 test a/b.rs",
        "CLI-01 run a/b.rs::t",
        "CLI-01 test a/b.rs::t extra",
        "DAT-02  runs-only",
    ] {
        let text = format!("DAT-03 runs-only\n{line}\n");
        assert_eq!(
            parse_credits(&text),
            Err(vec![format!(
                "credits.txt:2: {line:?} is not ID runs-only or ID test PATH::NAME"
            )]),
            "{line:?}"
        );
    }
}

#[test]
fn a_credit_that_holds_gives_no_problem() {
    let root = tempfile::tempdir().expect("a folder");
    fs::write(root.path().join("t.rs"), "#[test]\nfn builds() {}\n").expect("a test");
    let credits = [
        ("DAT-02".to_owned(), Credit::RunsOnly),
        ("CLI-01".to_owned(), test("t.rs", "builds")),
    ];
    let requirements = ["CLI-01", "DAT-02"].map(str::to_owned);
    assert_eq!(
        check_credits(&credits, &requirements, &[], root.path()),
        Vec::<String>::new()
    );
}

#[test]
fn each_credit_that_does_not_hold_is_named() {
    let root = tempfile::tempdir().expect("a folder");
    fs::write(root.path().join("t.rs"), "fn builds_more() {}\n").expect("a test");
    let refusing = Program {
        path: PathBuf::from("p.py"),
        requirements: vec!["DAT-02".to_owned()],
        expect: Expect::Refused("TY2002".to_owned()),
    };
    let running = Program {
        expect: Expect::Runs,
        requirements: vec!["DAT-03".to_owned()],
        ..refusing.clone()
    };
    let credits = [
        ("EXP-99".to_owned(), Credit::RunsOnly),
        ("DAT-02".to_owned(), Credit::RunsOnly),
        ("DAT-03".to_owned(), Credit::RunsOnly),
        ("EXP-01".to_owned(), test("t.rs", "builds_more")),
        ("CLI-01".to_owned(), test("t.rs", "builds")),
        ("SRC-06".to_owned(), test("missing.rs", "refuses")),
    ];
    let requirements = ["CLI-01", "DAT-02", "DAT-03", "EXP-01", "SRC-06"].map(str::to_owned);
    assert_eq!(
        check_credits(&credits, &requirements, &[refusing, running], root.path()),
        [
            "EXP-99: credited, but not a requirement of the release",
            "DAT-02: credited runs-only, but p.py refuses it",
            "EXP-01: only a requirement of the command, its diagnostics, its sources or \
             the oracle is credited to a test",
            "CLI-01: t.rs holds no test builds",
            "SRC-06: missing.rs holds no test refuses",
        ]
    );
}
