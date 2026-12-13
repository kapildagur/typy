use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use super::{counted, cpython, run_measured};

#[test]
fn the_instructions_are_read_from_cachegrind_s_line_i_refs() {
    let log =
        "==7== Cachegrind, a high-precision tracing profiler\n==7==\n==7== I refs:        9,863\n";
    assert_eq!(counted(log), Some(9863));
    assert_eq!(counted("==7== Cachegrind\n"), None);
}

#[test]
#[should_panic(expected = "does not start")]
fn a_tool_that_does_not_start_fails_the_suite_with_its_command() {
    let _ = cpython(OsStr::new("/nonexistent/python3.15"), Path::new("p.py"));
}

#[test]
fn the_counting_run_has_none_of_the_suite_s_environment_and_starts_in_the_root() {
    assert!(
        std::env::var_os("CARGO_MANIFEST_DIR").is_some(),
        "cargo sets it"
    );
    let folder = tempfile::tempdir().expect("a folder");
    let program = folder.path().join("environment");
    fs::write(
        &program,
        "#!/bin/sh\n/bin/cat /proc/self/environ\nprintf 'peak-rss-kib 1\\n' >&3\n",
    )
    .expect("the program");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("executable");
    let (ran, figures) = run_measured(&program, &folder.path().join("figures"));
    let environment = String::from_utf8(ran.stdout).expect("text");
    assert!(environment.contains("PWD=/\0"), "{environment:?}");
    assert!(!environment.contains("CARGO"), "{environment:?}");
    assert_eq!(figures, "peak-rss-kib 1\n");
}
