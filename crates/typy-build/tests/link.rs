//! A program that calls the runtime links with the archive of the TyPy home that `make`
//! lays out in `build/home`, runs, and links to the same bytes each time.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use typy_build::{Home, Symbols, link};

/// Returns the home `make runtime` lays out.
fn home() -> Home {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/home");
    Home::at(&root).expect("a home; run make -C crates/typy-build runtime")
}

/// Returns the object file of `tests/data/hello.c`, which writes `hello` through the
/// runtime.
fn object(folder: &Path) -> Vec<u8> {
    let object = folder.join("hello.o");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/hello.c");
    let status = Command::new("musl-gcc")
        .arg("-c")
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .status()
        .expect("musl-gcc runs");
    assert!(status.success());
    fs::read(&object).expect("the object file")
}

/// Links the program `name` in `folder` and returns its path.
fn linked(folder: &Path, object: &[u8], name: &str, symbols: Symbols) -> PathBuf {
    let output = folder.join(name);
    link(&home(), object, &output, symbols).expect("a program");
    output
}

#[test]
fn a_program_that_calls_the_runtime_runs_and_writes_through_it() {
    let folder = tempfile::tempdir().expect("a folder");
    let object = object(folder.path());
    for symbols in [Symbols::Keep, Symbols::Strip] {
        let program = linked(folder.path(), &object, "hello", symbols);
        let run = Command::new(&program).output().expect("the program runs");
        assert_eq!(
            (run.status.code(), run.stdout.as_slice()),
            (Some(0), b"hello\n".as_slice())
        );
    }
}

#[test]
fn a_program_links_to_the_same_bytes_each_time() {
    let folder = tempfile::tempdir().expect("a folder");
    let object = object(folder.path());
    for symbols in [Symbols::Keep, Symbols::Strip] {
        let first = linked(folder.path(), &object, "first", symbols);
        let second = linked(folder.path(), &object, "second", symbols);
        assert_eq!(
            fs::read(first).expect("a program"),
            fs::read(second).expect("a program")
        );
    }
}
