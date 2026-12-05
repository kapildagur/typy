use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{Home, root};
use crate::error::BuildError;

/// Returns the root `root` gives, which must be one.
fn found(variable: Option<&str>, executable: &str) -> PathBuf {
    root(variable.map(Into::into), Ok(PathBuf::from(executable))).expect("a root")
}

#[test]
fn typy_home_names_the_home_when_it_is_set() {
    let home = root(Some("/opt/typy".into()), Err(io::Error::other("unused")));
    assert_eq!(home.expect("a root"), Path::new("/opt/typy"));
}

#[test]
fn without_typy_home_the_home_is_the_folder_above_the_one_that_holds_typy() {
    for variable in [None, Some("")] {
        assert_eq!(
            found(variable, "/usr/local/bin/typy"),
            Path::new("/usr/local")
        );
    }
}

#[test]
fn a_typy_at_or_just_below_the_root_has_the_root_as_its_home() {
    for executable in ["/typy", "/bin/typy"] {
        assert_eq!(found(None, executable), Path::new("/"));
    }
}

#[test]
fn an_executable_whose_path_is_unknown_has_no_home() {
    let error = root(None, Err(io::Error::other("no /proc"))).expect_err("no root");
    assert!(matches!(error, BuildError::Executable(_)));
}

#[test]
fn a_home_without_the_runtime_archive_is_refused() {
    let folder = tempfile::tempdir().expect("a folder");
    let error = Home::at(folder.path()).expect_err("no archive");
    let BuildError::MissingRuntime { archive } = error else {
        panic!("{error:?}")
    };
    assert_eq!(
        archive,
        folder
            .path()
            .join("lib/typy/x86_64-unknown-linux-musl/libtypy_runtime.a")
    );
}

#[test]
fn a_home_with_the_runtime_archive_gives_its_folder_and_its_archive() {
    let folder = tempfile::tempdir().expect("a folder");
    let archive = folder
        .path()
        .join("lib/typy/x86_64-unknown-linux-musl/libtypy_runtime.a");
    fs::create_dir_all(archive.parent().expect("a folder")).expect("folders");
    fs::write(&archive, b"!<arch>\n").expect("an archive");
    let home = Home::at(folder.path()).expect("a home");
    assert_eq!(
        (home.root(), home.runtime()),
        (folder.path(), archive.as_path())
    );
}

#[test]
fn locate_reads_typy_home_and_the_path_of_the_running_executable() {
    let expected =
        root(env::var_os("TYPY_HOME"), env::current_exe()).and_then(|root| Home::at(&root));
    assert_eq!(format!("{:?}", Home::locate()), format!("{expected:?}"));
}
