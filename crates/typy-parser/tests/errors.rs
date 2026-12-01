//! The parser reports each error of the table with CPython 3.15's class, message and place.

#[path = "support/error_cases.rs"]
mod error_cases;

use typy_lexer::{Source, Span};
use typy_parser::{ErrorClass, ParseOptions, parse_module};

/// Returns CPython's place of an error at `span` in `text`: line, offset, end line and end
/// offset, columns counted in characters from 1 on the error's first line.
fn place(text: &str, span: Span) -> [i32; 4] {
    let line_of = |offset: usize| text[..offset].matches('\n').count() + 1;
    let line_start = |offset: usize| text[..offset].rfind('\n').map_or(0, |index| index + 1);
    let start = span.start() as usize;
    let end = span.end() as usize;
    let first_line_start = line_start(start);
    let first_line = &text[first_line_start..];
    let first_line = &first_line[..first_line
        .find('\n')
        .map_or(first_line.len(), |index| index + 1)];
    let column = |byte_column: usize| {
        let mut boundary = byte_column.min(first_line.len());
        while !first_line.is_char_boundary(boundary) {
            boundary -= 1;
        }
        i32::try_from(first_line[..boundary].chars().count() + 1).expect("a column")
    };
    let as_i32 = |value: usize| i32::try_from(value).expect("a line");
    // An end just after a newline is at the end of that newline's line, as CPython ends a
    // NEWLINE token.
    let end_line_of = if end > start && text.as_bytes()[end - 1] == b'\n' {
        end - 1
    } else {
        end
    };
    [
        as_i32(line_of(start)),
        column(start - first_line_start),
        as_i32(line_of(end_line_of)),
        column(end - line_start(end_line_of)),
    ]
}

#[test]
fn each_case_is_reported_as_cpython_reports_it() {
    let mut mismatches = Vec::new();
    for case in error_cases::cases() {
        let source = Source::new(&case.source).expect("a source within the limits");
        let options = ParseOptions::default().with_type_comments(case.type_comments);
        let Err(error) = parse_module(&source, options) else {
            mismatches.push(format!(
                "{:?}: parsed, expected {} {:?}",
                case.source, case.class, case.message
            ));
            continue;
        };
        let actual = place(&case.source, error.span());
        let [line, offset, end_line, end_offset] = case.place;
        // CPython gives a MemoryError or a UnicodeDecodeError no place, an offset of 0 a
        // line and no column, and an end not after the start no end: only what CPython
        // gives is compared.
        let no_end = end_offset <= 0 || (end_line, end_offset) <= (line, offset);
        let same_place = if matches!(
            error.class(),
            ErrorClass::MemoryError | ErrorClass::UnicodeDecodeError
        ) {
            true
        } else if offset <= 0 {
            actual[0] == line
        } else if no_end {
            actual[..2] == case.place[..2]
        } else {
            actual == case.place
        };
        if error.class().name() != case.class || error.message() != case.message || !same_place {
            mismatches.push(format!(
                "{:?}\n    table:  {} {:?} {:?}\n    parser: {} {:?} {actual:?}",
                case.source,
                case.class,
                case.message,
                case.place,
                error.class().name(),
                error.message(),
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} cases differ:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

#[test]
fn sources_as_deep_as_cpython_accepts_parse() {
    for text in [
        format!("{}1\n", "-".repeat(5967)),
        format!("{}x\n", "not ".repeat(5968)),
        format!("{}0\n", "lambda: ".repeat(2983)),
        format!("{}c\n", "a if b else ".repeat(2984)),
        format!("{}b\n", "a ** ".repeat(2984)),
        format!("{}1{}\n", "(".repeat(200), ")".repeat(200)),
    ] {
        let source = Source::new(&text).expect("a source within the limits");
        assert!(
            parse_module(&source, ParseOptions::default()).is_ok(),
            "{text:.40}"
        );
    }
}
