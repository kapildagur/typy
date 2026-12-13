use super::{
    CAPACITY, RAISED, Site, Text, typy_raise, typy_raise_recursion, typy_report_uncaught,
    typy_traceback_add, uncaught,
};
use crate::io::tests::written_error;
use crate::tests::serial;

/// Returns a site of the source `/home/ada/average.py` at `line` in `function`, which
/// lives as long as the program, as the code generator's do.
fn site(function: &'static [u8], line: u32) -> &'static Site {
    Box::leak(Box::new(Site {
        path: Text::of(b"/home/ada/average.py"),
        function: Text::of(function),
        line,
    }))
}

/// Raises an exception of the class named `class` with `message`.
fn raise(class: &'static [u8], message: &'static [u8]) {
    typy_raise(Text::of(class), Text::of(message));
}

/// Returns what reporting the exception being raised writes, and forgets that it was
/// uncaught, as each test's program is its own.
pub(crate) fn reported() -> String {
    written_error();
    typy_report_uncaught();
    assert!(uncaught());
    forget_uncaught();
    String::from_utf8(written_error()).expect("ASCII")
}

/// Forgets that an exception reached the program's end, as each test's program is its
/// own.
pub(crate) fn forget_uncaught() {
    RAISED.get().uncaught = false;
}

#[test]
fn an_uncaught_exception_is_written_as_cpython_writes_its_traceback() {
    let _state = serial();
    raise(b"ZeroDivisionError", b"division by zero");
    for (function, line) in [(b"average".as_slice(), 4), (b"report", 7), (b"<module>", 9)] {
        typy_traceback_add(site(function, line));
    }
    assert_eq!(
        reported(),
        "Traceback (most recent call last):\n  \
           File \"/home/ada/average.py\", line 9, in <module>\n  \
           File \"/home/ada/average.py\", line 7, in report\n  \
           File \"/home/ada/average.py\", line 4, in average\n\
         ZeroDivisionError: division by zero\n"
    );
}

#[test]
fn a_run_of_one_place_is_written_three_times_then_counted() {
    let _state = serial();
    for (count, counted) in [
        (3, ""),
        (4, "  [Previous line repeated 1 more time]\n"),
        (1000, "  [Previous line repeated 997 more times]\n"),
    ] {
        typy_raise(
            Text::of(b"RecursionError"),
            Text::of(b"maximum recursion depth exceeded"),
        );
        let recursive = site(b"descend", 2);
        for _ in 1..count {
            typy_traceback_add(recursive);
        }
        // A second site at the same place joins the run, as CPython compares places.
        typy_traceback_add(site(b"descend", 2));
        typy_traceback_add(site(b"<module>", 4));
        let line = "  File \"/home/ada/average.py\", line 2, in descend\n";
        assert_eq!(
            reported(),
            format!(
                "Traceback (most recent call last):\n  \
                   File \"/home/ada/average.py\", line 4, in <module>\n\
                 {}{counted}RecursionError: maximum recursion depth exceeded\n",
                line.repeat(3)
            ),
            "{count}"
        );
    }
}

#[test]
fn an_exception_without_frames_or_message_is_its_class_alone() {
    let _state = serial();
    raise(b"MemoryError", b"");
    assert_eq!(reported(), "MemoryError\n");
}

#[test]
fn a_new_exception_starts_its_own_traceback() {
    let _state = serial();
    raise(b"ValueError", b"first");
    typy_traceback_add(site(b"first", 1));
    raise(b"ValueError", b"negative shift count");
    typy_traceback_add(site(b"<module>", 3));
    assert_eq!(
        reported(),
        "Traceback (most recent call last):\n  \
           File \"/home/ada/average.py\", line 3, in <module>\n\
         ValueError: negative shift count\n"
    );
}

#[test]
fn a_full_traceback_keeps_its_outermost_frame_last() {
    let _state = serial();
    raise(b"ValueError", b"deep");
    let deepest = u32::try_from(CAPACITY).expect("a line") + 5;
    for line in (1..=deepest).rev() {
        typy_traceback_add(site(b"step", line));
    }
    typy_traceback_add(site(b"<module>", 1_000_000));
    let text = reported();
    assert_eq!(text.matches("  File ").count(), CAPACITY);
    assert!(text.starts_with(
        "Traceback (most recent call last):\n  \
           File \"/home/ada/average.py\", line 1000000, in <module>\n  \
           File \"/home/ada/average.py\", line 7, in step\n"
    ));
    assert!(
        text.ends_with("line 1029, in step\nValueError: deep\n"),
        "{text}"
    );
}

#[test]
fn frames_at_one_line_of_other_functions_or_sources_are_runs_of_their_own() {
    let _state = serial();
    raise(b"ValueError", b"negative shift count");
    typy_traceback_add(site(b"shift", 3));
    typy_traceback_add(site(b"<module>", 3));
    typy_traceback_add(Box::leak(Box::new(Site {
        path: Text::of(b"/home/ada/main.py"),
        function: Text::of(b"<module>"),
        line: 3,
    })));
    assert_eq!(
        reported(),
        "Traceback (most recent call last):\n  \
           File \"/home/ada/main.py\", line 3, in <module>\n  \
           File \"/home/ada/average.py\", line 3, in <module>\n  \
           File \"/home/ada/average.py\", line 3, in shift\n\
         ValueError: negative shift count\n"
    );
}

#[test]
fn a_frame_past_the_stack_s_limit_raises_recursion_error() {
    let _state = serial();
    typy_raise_recursion();
    assert_eq!(
        reported(),
        "RecursionError: maximum recursion depth exceeded\n"
    );
}

#[test]
fn a_message_built_from_parts_is_their_join_cut_to_the_buffer_unless_allocated() {
    let _state = serial();
    let mut digits = [0_u8; 20];
    let length = super::decimal(2, &mut digits);
    super::raise_built(
        b"TypeError",
        &[
            b"ord() expected a character, but string of length ",
            length,
            b" found",
        ],
    );
    assert_eq!(
        reported(),
        "TypeError: ord() expected a character, but string of length 2 found\n"
    );
    let long = [b'x'; 1100];
    super::raise_built(b"ValueError", &[&long[..800], &long[..300]]);
    assert_eq!(reported(), format!("ValueError: {}\n", "x".repeat(1024)));
    // An allocated message is whole, and freed once written or replaced.
    let live = crate::alloc::live();
    super::raise_allocated(b"ValueError", &[&long[..800], &long[..300]]);
    assert_eq!(crate::alloc::live(), live + 1);
    assert_eq!(reported(), format!("ValueError: {}\n", "x".repeat(1100)));
    assert_eq!(crate::alloc::live(), live);
    super::raise_allocated(b"ValueError", &[&long[..]]);
    super::raise_built(b"ValueError", &[b"short"]);
    assert_eq!(crate::alloc::live(), live);
    assert_eq!(reported(), "ValueError: short\n");
    assert_eq!(
        super::decimal(u64::MAX, &mut digits),
        b"18446744073709551615"
    );
}
