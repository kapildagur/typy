use std::ffi::OsStr;
use std::path::Path;

use super::{counted, cpython};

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
