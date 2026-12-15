//! The `typy` command run as a subprocess: its output, its files and its exit status,
//! for success, a program with errors, a wrong use and an internal error.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

/// Returns the TyPy home `make runtime` lays out.
fn home() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/home")
}

/// Returns a new folder holding the source `name` of `text`.
fn folder_with(name: &str, text: &str) -> TempDir {
    let folder = tempfile::tempdir().expect("a folder");
    fs::write(folder.path().join(name), text).expect("a source");
    folder
}

/// Runs `typy` with `arguments` in `folder`, with the TyPy home `home`.
fn typy(folder: &Path, home: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_typy"))
        .args(arguments)
        .current_dir(folder)
        .env("TYPY_HOME", home)
        .output()
        .expect("typy runs")
}

/// Returns the status, the standard output and the standard error of `output`.
fn ended(output: &Output) -> (Option<i32>, String, String) {
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn build_writes_the_program_named_after_the_source_in_the_current_folder() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    for mode in [None, Some("--release"), Some("--release-small")] {
        let mut arguments = vec!["build", "hello.py"];
        arguments.extend(mode);
        let built = typy(folder.path(), &home(), &arguments);
        assert_eq!(
            ended(&built),
            (Some(0), String::new(), String::new()),
            "{mode:?}"
        );
        let ran = Command::new(folder.path().join("hello"))
            .output()
            .expect("the program runs");
        assert_eq!(ended(&ran), (Some(0), "3\n".to_owned(), String::new()));
    }
}

#[test]
fn build_writes_to_the_path_given() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    let built = typy(
        folder.path(),
        &home(),
        &["build", "hello.py", "-o", "greeting"],
    );
    assert_eq!(built.status.code(), Some(0));
    assert!(folder.path().join("greeting").is_file());
    assert!(!folder.path().join("hello").exists());
}

#[test]
fn build_emit_writes_each_stage_with_its_suffix() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    for (stage, suffix) in [
        ("tokens", "tokens"),
        ("ast", "ast"),
        ("typed-ast", "typed-ast"),
        ("tyir", "tyir"),
        ("llvm-ir", "ll"),
        ("asm", "s"),
        ("obj", "o"),
    ] {
        let built = typy(
            folder.path(),
            &home(),
            &["build", "hello.py", "--emit", stage],
        );
        assert_eq!(built.status.code(), Some(0), "{stage}");
        assert!(
            folder.path().join(format!("hello.{suffix}")).is_file(),
            "{stage}"
        );
    }
    let tyir = fs::read_to_string(folder.path().join("hello.tyir")).expect("TyIR");
    // The source is named by its absolute path, as a traceback names it.
    let first = tyir.lines().next().unwrap_or_default();
    assert!(
        first.starts_with("source \"/") && first.ends_with("/hello.py\""),
        "{tyir}"
    );
    assert!(
        tyir.contains("\nfunction @__main__() -> None {\n"),
        "{tyir}"
    );
}

#[test]
fn run_builds_the_program_runs_it_and_leaves_nothing_behind() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    let ran = typy(
        folder.path(),
        &home(),
        &["run", "--release", "hello.py", "--", "an argument"],
    );
    assert_eq!(ended(&ran), (Some(0), "3\n".to_owned(), String::new()));
    assert_eq!(fs::read_dir(folder.path()).expect("a folder").count(), 1);
}

#[test]
fn run_without_a_temporary_folder_writes_nothing_and_says_why() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    let ran = Command::new(env!("CARGO_BIN_EXE_typy"))
        .args(["run", "hello.py"])
        .current_dir(folder.path())
        .env("TYPY_HOME", home())
        .env("TMPDIR", folder.path().join("missing"))
        .output()
        .expect("typy runs");
    let (status, output, errors) = ended(&ran);
    assert_eq!((status, output.as_str()), (Some(1), ""));
    assert!(errors.starts_with("error[TY1003]: "), "{errors}");
}

#[test]
fn a_program_with_errors_is_reported_with_status_1_and_not_run() {
    let folder = folder_with("total.py", "print(total)\n");
    for command in ["check", "build", "run"] {
        let checked = typy(folder.path(), &home(), &[command, "total.py"]);
        let (status, output, errors) = ended(&checked);
        assert_eq!((status, output.as_str()), (Some(1), ""), "{command}");
        assert!(errors.starts_with("error[TY2004]: "), "{errors}");
        assert!(errors.contains(" --> total.py:1:7\n"), "{errors}");
    }
    assert_eq!(fs::read_dir(folder.path()).expect("a folder").count(), 1);
}

#[test]
fn check_of_a_valid_program_says_nothing() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    let checked = typy(folder.path(), &home(), &["check", "hello.py"]);
    assert_eq!(ended(&checked), (Some(0), String::new(), String::new()));
}

#[test]
fn a_wrong_use_is_reported_by_clap_with_status_2_and_help_with_status_0() {
    let folder = tempfile::tempdir().expect("a folder");
    let missing = typy(folder.path(), &home(), &["build"]);
    assert_eq!(missing.status.code(), Some(2));
    let both = typy(
        folder.path(),
        &home(),
        &["build", "a.py", "--release", "--release-small"],
    );
    assert_eq!(both.status.code(), Some(2));
    let help = typy(folder.path(), &home(), &["--help"]);
    let (status, output, errors) = ended(&help);
    assert_eq!((status, errors.as_str()), (Some(0), ""));
    assert!(output.contains("Usage: typy <COMMAND>"), "{output}");
    assert!(!output.contains('\u{1b}'), "no colour in a pipe");
}

#[test]
fn a_home_without_the_runtime_is_an_error_of_the_installation_with_status_1() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    let empty = tempfile::tempdir().expect("a folder");
    let built = typy(folder.path(), empty.path(), &["build", "hello.py"]);
    let (status, _, errors) = ended(&built);
    assert_eq!(status, Some(1));
    assert!(
        errors.starts_with("error[TY8001]: the runtime archive "),
        "{errors}"
    );
}

#[test]
fn a_link_that_fails_is_an_internal_error_with_status_101() {
    let folder = folder_with("hello.py", "print(1 + 2)\n");
    let broken = tempfile::tempdir().expect("a folder");
    let archive = broken
        .path()
        .join("lib/typy/x86_64-unknown-linux-musl/libtypy_runtime.a");
    fs::create_dir_all(archive.parent().expect("a folder")).expect("folders");
    fs::write(&archive, b"not an archive").expect("a broken archive");
    let built = typy(folder.path(), broken.path(), &["build", "hello.py"]);
    let (status, _, errors) = ended(&built);
    assert_eq!(status, Some(101));
    assert!(
        errors.starts_with("error[TY9000]: internal error: the linker driver musl-gcc failed"),
        "{errors}"
    );
}
