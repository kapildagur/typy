use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;
use typy_build::Home;
use typy_diagnostics::{Code, Diagnostic};

use crate::{Mode, Outcome, Request, Stage, Status, run};

/// Returns a new folder holding the source `name` of `text`, and the source's path.
fn source(name: &str, text: &[u8]) -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join(name);
    fs::write(&path, text).expect("a source");
    (folder, path)
}

/// Returns the TyPy home `make runtime` lays out.
fn home() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/home")
}

/// Returns the code, the message and whether it has a place, of each diagnostic of
/// `outcome`.
fn reported(outcome: &Outcome) -> Vec<(Code, String, bool)> {
    outcome
        .diagnostics()
        .iter()
        .map(|diagnostic| {
            (
                diagnostic.code(),
                diagnostic.message().to_owned(),
                diagnostic.is_placed(),
            )
        })
        .collect()
}

/// Returns the one diagnostic of `outcome`.
fn only(outcome: &Outcome) -> &Diagnostic {
    let [diagnostic] = outcome.diagnostics() else {
        panic!("{:?}", outcome.diagnostics())
    };
    diagnostic
}

#[test]
fn a_program_prints_what_cpython_prints_in_each_mode() {
    let (folder, path) = source("sum.py", b"print(1 + 2)\n");
    for (mode, name) in [
        (Mode::Debug, "debug"),
        (Mode::Release, "release"),
        (Mode::ReleaseSmall, "small"),
    ] {
        let output = folder.path().join(name);
        let request = Request::new(&path, Stage::Program)
            .with_mode(mode)
            .with_output(&output)
            .with_home(&home());
        let outcome = run(&request);
        assert_eq!(
            (outcome.status(), reported(&outcome)),
            (Status::Success, vec![])
        );
        let ran = Command::new(&output).output().expect("the program runs");
        assert_eq!(
            (ran.status.code(), ran.stdout.as_slice()),
            (Some(0), b"3\n".as_slice())
        );
    }
    let small = fs::read(folder.path().join("small")).expect("a program");
    assert!(
        !small.windows(8).any(|window| window == b".symtab\0"),
        "stripped"
    );
}

#[test]
fn each_stage_writes_its_form() {
    let (folder, path) = source("sum.py", b"print(1 + 2)\n");
    let cases: [(Stage, &[u8]); 7] = [
        (Stage::Tokens, b"NAME 0..5 \"print\"\nOP 5..6 \"(\"\n"),
        (Stage::Ast, b"Module\n  body: [\n"),
        (Stage::TypedAst, b"Expr"),
        (Stage::Tyir, b"source \""),
        (Stage::LlvmIr, b"; ModuleID = '__main__'"),
        (Stage::Assembly, b"\t.text\n\t.file\t\"__main__\""),
        (Stage::Object, b"\x7fELF"),
    ];
    for (stage, start) in cases {
        let output = folder.path().join(format!("{stage:?}"));
        let outcome = run(&Request::new(&path, stage).with_output(&output));
        assert_eq!(outcome.status(), Status::Success, "{stage:?}");
        let written = fs::read(&output).expect("the form");
        assert!(
            written.starts_with(start),
            "{stage:?}: {:?}",
            String::from_utf8_lossy(&written)
        );
    }
    // A traceback names the source by its absolute path, as CPython names the script.
    let tyir = fs::read_to_string(folder.path().join("Tyir")).expect("TyIR");
    let first = format!("source {:?}\n", path.display().to_string());
    assert!(tyir.starts_with(&first), "{tyir}");
}

#[test]
fn checking_writes_nothing() {
    let (folder, path) = source("sum.py", b"print(1 + 2)\n");
    let outcome = run(&Request::new(&path, Stage::Check));
    assert_eq!(
        (outcome.status(), outcome.text()),
        (Status::Success, "print(1 + 2)\n")
    );
    assert_eq!(fs::read_dir(folder.path()).expect("a folder").count(), 1);
}

#[test]
fn a_source_whose_name_does_not_end_with_py_is_refused() {
    let (_folder, path) = source("sum.txt", b"print(1 + 2)\n");
    let outcome = run(&Request::new(&path, Stage::Check));
    let refused = only(&outcome);
    assert_eq!(
        (refused.code(), refused.message()),
        (
            Code::SOURCE_NAME,
            format!(
                "{} is not a Python source: its name does not end with .py",
                path.display()
            )
            .as_str()
        )
    );
    assert_eq!((outcome.status(), outcome.text()), (Status::Failure, ""));
}

#[test]
fn a_source_that_cannot_be_read_is_named_with_the_reason() {
    let folder = tempfile::tempdir().expect("a folder");
    let missing = folder.path().join("missing.py");
    let directory = folder.path().join("directory.py");
    fs::create_dir(&directory).expect("a folder");
    for (path, reason) in [
        (&missing, "No such file or directory (os error 2)"),
        (&directory, "Is a directory (os error 21)"),
    ] {
        let outcome = run(&Request::new(path, Stage::Check));
        assert_eq!(
            reported(&outcome),
            [(
                Code::SOURCE_UNREADABLE,
                format!("{} cannot be read: {reason}", path.display()),
                false
            )]
        );
    }
}

#[test]
fn a_source_larger_than_the_lexer_takes_is_refused_unread() {
    let large = vec![b'#'; typy_lexer::MAX_SOURCE_LENGTH + 1];
    let (_folder, path) = source("large.py", &large);
    let outcome = run(&Request::new(&path, Stage::Check));
    assert_eq!(
        reported(&outcome),
        [(
            Code::SOURCE_UNREADABLE,
            format!(
                "{} cannot be read: it is larger than 16777216 bytes, the most TyPy reads",
                path.display()
            ),
            false
        )]
    );
}

#[test]
fn a_source_that_is_not_utf8_is_cpython_s_error_at_its_first_bad_byte() {
    let (_folder, path) = source("latin.py", b"x = 1\n\xff = 2\n");
    let outcome = run(&Request::new(&path, Stage::Check));
    let refused = only(&outcome);
    assert_eq!(
        (refused.code(), refused.message(), refused.span()),
        (
            Code::SYNTAX_ERROR,
            format!(
                "Non-UTF-8 code starting with '\\xff' in file {} on line 2, but no encoding \
                 declared; see https://peps.python.org/pep-0263/ for details",
                path.display()
            )
            .as_str(),
            6..9
        )
    );
    assert_eq!(outcome.text(), "x = 1\n\u{fffd} = 2\n");
}

#[test]
fn a_source_holding_a_null_byte_is_cpython_s_error_at_the_byte() {
    let (_folder, path) = source("null.py", b"print(1)\0\n");
    let outcome = run(&Request::new(&path, Stage::Check));
    let refused = only(&outcome);
    assert_eq!(
        (refused.code(), refused.message(), refused.span()),
        (
            Code::SYNTAX_ERROR,
            "source code cannot contain null bytes",
            8..9
        )
    );
}

#[test]
fn an_error_of_the_parser_or_the_resolver_has_the_code_of_its_class() {
    let cases: [(&[u8], Code, &str); 3] = [
        (b"x = = 1\n", Code::SYNTAX_ERROR, "invalid syntax"),
        (b"  x = 1\n", Code::INDENTATION_ERROR, "unexpected indent"),
        (
            b"nonlocal x\n",
            Code::SYNTAX_ERROR,
            "nonlocal declaration not allowed at module level",
        ),
    ];
    for (text, code, message) in cases {
        let (_folder, path) = source("refused.py", text);
        let outcome = run(&Request::new(&path, Stage::Check));
        assert_eq!(reported(&outcome), [(code, message.to_owned(), true)]);
    }
}

#[test]
fn a_warning_of_the_lexer_is_reported_before_the_errors_that_follow() {
    let (_folder, path) = source("warned.py", b"print(1 + 2)\nprint(\"\\d\")\n");
    let outcome = run(&Request::new(&path, Stage::Check));
    let first = &outcome.diagnostics()[0];
    assert_eq!(
        (first.code(), first.message()),
        (
            Code::SYNTAX_WARNING,
            "\"\\d\" is an invalid escape sequence. Such sequences will not work in the future. Did you mean \"\\\\d\"? A raw string is also an option."
        )
    );
}

#[test]
fn the_checker_s_errors_stop_the_run() {
    let (folder, path) = source("undefined.py", b"print(total)\n");
    let output = folder.path().join("undefined");
    let outcome = run(&Request::new(&path, Stage::Program).with_output(&output));
    assert_eq!(outcome.status(), Status::Failure);
    assert_eq!(only(&outcome).code(), Code::UNDEFINED_NAME);
    assert!(!output.exists());
}

#[test]
fn a_home_without_the_runtime_is_an_error_of_the_installation() {
    let (folder, path) = source("sum.py", b"print(1 + 2)\n");
    let empty = tempfile::tempdir().expect("a folder");
    let output = folder.path().join("sum");
    let request = Request::new(&path, Stage::Program)
        .with_output(&output)
        .with_home(empty.path());
    let outcome = run(&request);
    assert_eq!(only(&outcome).code(), Code::MISSING_RUNTIME);
    assert_eq!(outcome.status(), Status::Failure);
}

#[test]
fn without_a_home_given_the_home_of_the_running_typy_is_used() {
    let (folder, path) = source("sum.py", b"print(1 + 2)\n");
    let output = folder.path().join("sum");
    let outcome = run(&Request::new(&path, Stage::Program).with_output(&output));
    let expected: Vec<Code> = match Home::locate() {
        Ok(_) => vec![],
        Err(_) => vec![Code::MISSING_RUNTIME],
    };
    let codes: Vec<Code> = outcome.diagnostics().iter().map(Diagnostic::code).collect();
    assert_eq!(codes, expected);
}

#[test]
fn an_output_that_cannot_be_written_is_named_and_left_as_it_was() {
    let (folder, path) = source("sum.py", b"print(1 + 2)\n");
    let missing = folder.path().join("missing");
    let directory = folder.path().join("directory");
    fs::create_dir(&directory).expect("a folder");
    fs::write(directory.join("kept"), b"").expect("a file");
    // A program is linked in a new folder beside its output, so a missing folder is
    // named as such.
    let cases = [
        (
            Stage::LlvmIr,
            missing.join("sum.ll"),
            missing.join("sum.ll"),
        ),
        (Stage::LlvmIr, directory.clone(), directory.clone()),
        (Stage::Program, missing.join("sum"), missing.clone()),
    ];
    for (stage, output, named) in cases {
        let request = Request::new(&path, stage)
            .with_output(&output)
            .with_home(&home());
        let outcome = run(&request);
        let refused = only(&outcome);
        assert_eq!(
            refused.code(),
            Code::OUTPUT_UNWRITABLE,
            "{}",
            refused.message()
        );
        let named = format!("{} cannot be written: ", named.display());
        assert!(
            refused.message().starts_with(&named),
            "{}",
            refused.message()
        );
    }
    assert_eq!(fs::read_dir(&directory).expect("a folder").count(), 1);
}

#[test]
fn the_tokens_of_a_source_the_lexer_refuses_are_its_syntax_error() {
    let (folder, path) = source("broken.py", b"x = 'open\n");
    let output = folder.path().join("tokens");
    let outcome = run(&Request::new(&path, Stage::Tokens).with_output(&output));
    assert_eq!(outcome.status(), Status::Failure);
    assert_eq!(outcome.diagnostics()[0].code().to_string(), "TY0001");
    assert!(!output.exists());
}
