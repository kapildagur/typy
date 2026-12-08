use super::{
    differences, faster_than_cpython, reproduced, same_in_every_mode, without_recursion_depth,
    without_source_lines,
};
use crate::measure::Ran;

#[test]
fn a_run_differs_from_cpython_s_in_each_part_named() {
    let cpython = Ran {
        status: Some(0),
        stdout: b"3\n".to_vec(),
        stderr: Vec::new(),
    };
    assert_eq!(
        differences("debug", &cpython, &cpython),
        Vec::<String>::new()
    );
    let typy = Ran {
        status: Some(3),
        stdout: b"4\n".to_vec(),
        stderr: b"typy: memory leaked\n".to_vec(),
    };
    assert_eq!(
        differences("debug counting", &cpython, &typy),
        [
            "debug counting: its exit status is \"Some(3)\", and CPython's is \"Some(0)\"",
            "debug counting: its standard output is \"4\\n\", and CPython's is \"3\\n\"",
            "debug counting: its standard error is \"typy: memory leaked\\n\", and CPython's is \"\"",
        ]
    );
}

#[test]
fn memory_that_differs_by_mode_is_reported() {
    assert_eq!(same_in_every_mode(&[(1, 32), (1, 32), (1, 32)]), None);
    assert_eq!(
        same_in_every_mode(&[(1, 32), (2, 64), (1, 32)]),
        Some(
            "its allocations and peak heap bytes differ by mode: [(1, 32), (2, 64), (1, 32)]"
                .to_owned()
        )
    );
}

#[test]
fn two_builds_that_differ_are_reported() {
    assert_eq!(reproduced("release", b"ELF", b"ELF"), None);
    assert_eq!(
        reproduced("release", b"ELF", b"ELG"),
        Some("release: two builds differ".to_owned())
    );
}

#[test]
fn a_release_build_no_faster_than_cpython_is_reported() {
    assert_eq!(faster_than_cpython(1256, 65_000_000), None);
    assert_eq!(
        faster_than_cpython(70, 70),
        Some("built for release, it executes 70 instructions, and CPython 70".to_owned())
    );
}

#[test]
fn cpython_s_traceback_is_compared_without_the_source_lines_it_quotes() {
    let cpython = b"x.py:1: SyntaxWarning: kept\n    as it is\n\
        Traceback (most recent call last):\n  \
        File \"/home/ada/x.py\", line 4, in <module>\n    \
        print(1 << n)\n          \
        ~~^^~~\n\
        ValueError: negative shift count\n";
    assert_eq!(
        String::from_utf8(without_source_lines(cpython)).expect("text"),
        "x.py:1: SyntaxWarning: kept\n    as it is\n\
         Traceback (most recent call last):\n  \
         File \"/home/ada/x.py\", line 4, in <module>\n\
         ValueError: negative shift count\n"
    );
    assert_eq!(without_source_lines(b""), b"");
}

#[test]
fn the_depth_of_a_recursion_error_is_left_out_of_the_comparison() {
    let deep = b"Traceback (most recent call last):\n  \
        File \"/home/ada/x.py\", line 2, in f\n  \
        [Previous line repeated 996 more times]\n\
        RecursionError: maximum recursion depth exceeded\n";
    assert_eq!(
        String::from_utf8(without_recursion_depth(deep)).expect("text"),
        "Traceback (most recent call last):\n  \
         File \"/home/ada/x.py\", line 2, in f\n  \
         [Previous line repeated N more times]\n\
         RecursionError: maximum recursion depth exceeded\n"
    );
    let other = b"  [Previous line repeated 7 more times]\nValueError: x\n";
    assert_eq!(without_recursion_depth(other), other);
}
