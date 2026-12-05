use super::render;
use crate::code::Code;
use crate::diagnostic::{Diagnostic, Help};

/// Returns the byte offset of the `occurrence`-th `needle` in `text`, from 0.
fn at(text: &str, needle: &str, occurrence: usize) -> u32 {
    let offset = text
        .match_indices(needle)
        .nth(occurrence)
        .expect("the needle is in the text")
        .0;
    u32::try_from(offset).expect("a small text")
}

/// Returns the bytes of the `occurrence`-th `needle` in `text`.
fn span(text: &str, needle: &str, occurrence: usize) -> std::ops::Range<u32> {
    let start = at(text, needle, occurrence);
    start..start + u32::try_from(needle.len()).expect("a short needle")
}

#[test]
fn the_example_of_the_design_is_written_as_the_design_shows_it() {
    let text = "def count(items: int) -> int:\n    total = 0\n    for index in range(count):\n        total = \"none\"\n    return total\n";
    let diagnostic = Diagnostic::error(
        Code::TYPE_CHANGED,
        "'total' is an int here, and is assigned a str",
        span(text, "\"none\"", 0),
    )
    .with_span_label("a str")
    .with_label(span(text, "total", 0), "its type is fixed here")
    .with_help(Help::new(
        "TyPy fixes a variable's type at its first assignment",
    ));
    assert_eq!(
        render(&diagnostic, "sum.py", text),
        "error[TY2005]: 'total' is an int here, and is assigned a str\n \
         --> sum.py:4:17\n  \
         |\n\
         2 |     total = 0\n  \
         |     ----- its type is fixed here\n\
         3 |     for index in range(count):\n\
         4 |         total = \"none\"\n  \
         |                 ^^^^^^ a str\n  \
         |\n  \
         = help: TyPy fixes a variable's type at its first assignment\n"
    );
}

#[test]
fn lines_far_apart_are_separated_by_an_ellipsis_and_the_gutter_fits_the_widest_number() {
    let text = "x = 1\n\n\n\n\n\n\n\n\n\nx = \"a\"\n";
    let diagnostic = Diagnostic::warning(Code::SYNTAX_WARNING, "a warning", span(text, "\"a\"", 0))
        .with_label(span(text, "x", 0), "first");
    assert_eq!(
        render(&diagnostic, "far.py", text),
        "warning[TY0101]: a warning\n  \
         --> far.py:11:5\n   \
         |\n \
         1 | x = 1\n   \
         | - first\n\
         ...\n\
         11 | x = \"a\"\n   \
         |     ^^^\n"
    );
}

#[test]
fn a_certain_fix_shows_the_corrected_line_under_the_help() {
    let text = "def main():\n    print(1)\n";
    let end = at(text, ":", 0);
    let diagnostic = Diagnostic::error(
        Code::MISSING_ANNOTATION,
        "function 'main' has no return annotation",
        span(text, "main", 0),
    )
    .with_help(Help::replace("it returns no value", end..end, " -> None"));
    assert_eq!(
        render(&diagnostic, "main.py", text),
        "error[TY2003]: function 'main' has no return annotation\n \
         --> main.py:1:5\n  \
         |\n\
         1 | def main():\n  \
         |     ^^^^\n  \
         |\n  \
         = help: it returns no value\n  \
         |\n\
         1 | def main() -> None:\n"
    );
}

#[test]
fn the_column_counts_code_points_and_underlines_follow_tabs() {
    let text = "\t\u{e9}t\u{e9} = x\n";
    let diagnostic = Diagnostic::error(
        Code::UNDEFINED_NAME,
        "name 'x' is not defined",
        span(text, "x", 0),
    );
    assert_eq!(
        render(&diagnostic, "t.py", text),
        "error[TY2004]: name 'x' is not defined\n \
         --> t.py:1:8\n  \
         |\n\
         1 |     \u{e9}t\u{e9} = x\n  \
         |           ^\n"
    );
}

#[test]
fn a_span_over_several_lines_is_underlined_to_the_end_of_its_first() {
    let text = "a = (1 +\n     2)\n";
    let start = at(text, "(", 0);
    let end = at(text, ")", 0) + 1;
    let diagnostic = Diagnostic::error(Code::NOT_ASSIGNABLE, "not assignable", start..end)
        .with_span_label("an int");
    assert_eq!(
        render(&diagnostic, "m.py", text),
        "error[TY2001]: not assignable\n \
         --> m.py:1:5\n  \
         |\n\
         1 | a = (1 +\n  \
         |     ^^^^ an int\n"
    );
}

#[test]
fn an_empty_span_and_a_span_past_the_end_take_one_mark() {
    let text = "x = 1";
    let empty = Diagnostic::error(Code::SYNTAX_ERROR, "invalid syntax", 2..2);
    assert!(render(&empty, "e.py", text).ends_with("1 | x = 1\n  |   ^\n"));
    let past = Diagnostic::error(Code::SYNTAX_ERROR, "unexpected end", 40..90);
    assert!(render(&past, "e.py", text).contains("--> e.py:1:6\n"));
    assert!(render(&past, "e.py", text).ends_with("1 | x = 1\n  |      ^\n"));
}

#[test]
fn an_offset_inside_a_character_moves_back_to_its_start() {
    let text = "s = \"\u{e9}\"\n";
    let inside = at(text, "\u{e9}", 0) + 1;
    let diagnostic = Diagnostic::error(Code::SYNTAX_ERROR, "inside", inside..inside);
    assert!(render(&diagnostic, "c.py", text).contains("--> c.py:1:6\n"));
}

#[test]
fn every_line_ending_ends_a_line_and_an_empty_line_has_no_trailing_space() {
    let text = "a = 1\r\n\rb = 2\n";
    let diagnostic = Diagnostic::error(Code::SYNTAX_ERROR, "here", span(text, "b", 0))
        .with_label(span(text, "a", 0), "and here");
    assert_eq!(
        render(&diagnostic, "crlf.py", text),
        "error[TY0001]: here\n \
         --> crlf.py:3:1\n  \
         |\n\
         1 | a = 1\n  \
         | - and here\n\
         2 |\n\
         3 | b = 2\n  \
         | ^\n"
    );
}

#[test]
fn marks_starting_together_put_the_diagnostic_s_own_first() {
    let text = "x + y\n";
    let diagnostic = Diagnostic::error(Code::UNSUPPORTED_OPERATION, "no method", 0..5)
        .with_label(0..1, "an int");
    assert!(render(&diagnostic, "o.py", text).ends_with("1 | x + y\n  | ^^^^^\n  | - an int\n"));
}

#[test]
fn a_diagnostic_without_a_place_is_its_header_and_its_help() {
    let bare = Diagnostic::error_without_place(
        Code::MISSING_LINKER,
        "the linker driver musl-gcc did not start",
    );
    assert_eq!(
        render(&bare, "hello.py", "print(1)\n"),
        "error[TY8002]: the linker driver musl-gcc did not start\n"
    );
    let helped = bare.with_help(Help::new("install musl's tools"));
    assert_eq!(
        render(&helped, "hello.py", ""),
        "error[TY8002]: the linker driver musl-gcc did not start\n = help: install musl's tools\n"
    );
}
