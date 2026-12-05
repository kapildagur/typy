use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

use super::{Symbols, arguments, link, run};
use crate::error::BuildError;
use crate::home::Home;

/// Returns a home in a new folder whose runtime archive is empty, so a program that
/// calls no function of the runtime links with it.
fn empty_home() -> (TempDir, Home) {
    let folder = tempfile::tempdir().expect("a folder");
    let archive = folder
        .path()
        .join("lib/typy/x86_64-unknown-linux-musl/libtypy_runtime.a");
    fs::create_dir_all(archive.parent().expect("a folder")).expect("folders");
    fs::write(&archive, b"!<arch>\n").expect("an empty archive");
    let home = Home::at(folder.path()).expect("a home");
    (folder, home)
}

/// Returns the object file of `tests/data/main.c`, a program that exits with status 7.
fn object() -> Vec<u8> {
    let folder = tempfile::tempdir().expect("a folder");
    let object = folder.path().join("main.o");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/main.c");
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

/// Returns the names in `folder`.
fn names(folder: &Path) -> Vec<OsString> {
    let mut names: Vec<OsString> = fs::read_dir(folder)
        .expect("a folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    names.sort();
    names
}

#[test]
fn the_linker_driver_links_statically_and_drops_the_sections_no_one_uses() {
    let paths = [Path::new("rt.a"), Path::new("p.o"), Path::new("p")];
    let [runtime, object, program] = paths;
    let expected = |strip: &[&str]| -> Vec<OsString> {
        let mut list = vec!["-static"];
        list.extend(strip);
        list.extend(["-o", "p", "p.o", "rt.a", "-Wl,--gc-sections"]);
        list.into_iter().map(OsString::from).collect()
    };
    assert_eq!(
        arguments(runtime, object, program, Symbols::Keep),
        expected(&[])
    );
    assert_eq!(
        arguments(runtime, object, program, Symbols::Strip),
        expected(&["-s"])
    );
}

#[test]
fn a_program_is_linked_and_written_to_its_path_replacing_what_was_there() {
    let (_home_folder, home) = empty_home();
    let folder = tempfile::tempdir().expect("a folder");
    let output = folder.path().join("program");
    fs::write(&output, b"an older program").expect("a file");
    link(&home, &object(), &output, Symbols::Keep).expect("a program");
    let status = Command::new(&output).status().expect("the program runs");
    assert_eq!(status.code(), Some(7));
    assert_eq!(names(folder.path()), ["program"]);
    let mode = fs::metadata(&output).expect("a file").permissions().mode();
    assert_eq!(mode & 0o111, 0o111, "executable");
}

#[test]
fn a_stripped_program_has_no_table_of_symbols() {
    let (_home_folder, home) = empty_home();
    let folder = tempfile::tempdir().expect("a folder");
    let object = object();
    for (symbols, name, table) in [
        (Symbols::Keep, "kept", true),
        (Symbols::Strip, "stripped", false),
    ] {
        let output = folder.path().join(name);
        link(&home, &object, &output, symbols).expect("a program");
        let program = fs::read(&output).expect("the program");
        let has_table = program.windows(8).any(|window| window == b".symtab\0");
        assert_eq!(has_table, table, "{name}");
    }
}

#[test]
fn a_failed_link_gives_the_linker_s_errors_and_leaves_the_folder_as_it_was() {
    let (_home_folder, home) = empty_home();
    let folder = tempfile::tempdir().expect("a folder");
    let output = folder.path().join("program");
    fs::write(&output, b"an older program").expect("a file");
    let error = link(&home, b"no object file", &output, Symbols::Keep).expect_err("no program");
    let BuildError::LinkerFailed {
        linker,
        status,
        stderr,
    } = error
    else {
        panic!("{error:?}")
    };
    assert_eq!((linker.as_str(), status.code()), ("musl-gcc", Some(1)));
    assert!(stderr.contains("file format not recognized"), "{stderr}");
    assert_eq!(fs::read(&output).expect("the file"), b"an older program");
    assert_eq!(names(folder.path()), ["program"]);
}

#[test]
fn a_linker_driver_that_does_not_start_is_named() {
    let (_home_folder, home) = empty_home();
    let folder = tempfile::tempdir().expect("a folder");
    let output = folder.path().join("program");
    let error = run(
        "typy-no-such-linker",
        &home,
        &object(),
        &output,
        Symbols::Keep,
    )
    .expect_err("no linker");
    let BuildError::LinkerNotStarted { linker, source } = error else {
        panic!("{error:?}")
    };
    assert_eq!(
        (linker.as_str(), source.kind()),
        ("typy-no-such-linker", io::ErrorKind::NotFound)
    );
    assert_eq!(names(folder.path()), Vec::<OsString>::new());
}

#[test]
fn the_linker_driver_gets_path_alone_from_the_environment() {
    let (_home_folder, home) = empty_home();
    let folder = tempfile::tempdir().expect("a folder");
    let dump = folder.path().join("environment");
    let linker = folder.path().join("linker");
    fs::write(
        &linker,
        format!("#!/bin/sh\nenv > '{}'\nexit 1\n", dump.display()),
    )
    .expect("a script");
    fs::set_permissions(&linker, fs::Permissions::from_mode(0o755)).expect("executable");
    let output = folder.path().join("program");
    let linker = linker.to_str().expect("a path of text");
    run(linker, &home, &object(), &output, Symbols::Keep).expect_err("the script fails");
    let environment = fs::read_to_string(&dump).expect("the environment");
    let mut names: Vec<&str> = environment
        .lines()
        .map(|line| line.split('=').next().expect("a name"))
        .collect();
    names.sort_unstable();
    // The shell sets the folder it runs in itself.
    assert_eq!(names, ["PATH", "PWD"]);
}

#[test]
fn a_folder_that_does_not_exist_is_named() {
    let (_home_folder, home) = empty_home();
    let folder = tempfile::tempdir().expect("a folder");
    let missing = folder.path().join("missing");
    let error =
        link(&home, &object(), &missing.join("program"), Symbols::Keep).expect_err("no folder");
    let BuildError::Io { path, source } = error else {
        panic!("{error:?}")
    };
    assert_eq!((path, source.kind()), (missing, io::ErrorKind::NotFound));
}

#[test]
fn an_output_that_is_a_folder_is_named_and_left_as_it_was() {
    let (_home_folder, home) = empty_home();
    let folder = tempfile::tempdir().expect("a folder");
    let output = folder.path().join("program");
    fs::create_dir(&output).expect("a folder");
    fs::write(output.join("kept"), b"").expect("a file");
    let error = link(&home, &object(), &output, Symbols::Keep).expect_err("a folder");
    let BuildError::Io { path, .. } = error else {
        panic!("{error:?}")
    };
    assert_eq!(path, output);
    assert_eq!(names(folder.path()), ["program"]);
    assert_eq!(names(&output), ["kept"]);
}
