//! Tests of source text, spans, line positions and the cursor.

use std::ops::Range;

use super::{Cursor, LineIndex, MAX_SOURCE_LENGTH, Position, Source, SourceError, Span};

#[test]
fn text_within_the_limit_is_accepted() {
    let source = Source::new("x = 1\n").expect("a small source");
    assert_eq!(source.text(), "x = 1\n");
    assert_eq!(source.start(), 0);
}

#[test]
fn text_over_the_limit_is_refused_with_its_length() {
    let text = "x".repeat(MAX_SOURCE_LENGTH + 1);
    let error = Source::new(&text).expect_err("too large");
    assert_eq!(
        error,
        SourceError::TooLarge {
            length: MAX_SOURCE_LENGTH + 1
        }
    );
    assert_eq!(
        error.to_string(),
        "source is 16777217 bytes, more than the limit of 16777216 bytes"
    );
}

#[test]
fn text_at_the_limit_is_accepted() {
    let text = "x".repeat(MAX_SOURCE_LENGTH);
    assert!(Source::new(&text).is_ok());
}

#[test]
fn a_null_character_is_refused_with_its_offset_and_cpython_message() {
    let error = Source::new("x = '\0'\n").expect_err("a NUL");
    assert_eq!(error, SourceError::NullCharacter { offset: 5 });
    assert_eq!(error.to_string(), "source code cannot contain null bytes");
}

#[test]
fn a_leading_byte_order_mark_is_skipped() {
    let source = Source::new("\u{feff}x\n").expect("a source");
    assert_eq!(source.start(), 3);
    assert_eq!(source.slice(Span::new(3, 4)), "x");
}

#[test]
fn a_byte_order_mark_after_the_start_is_text() {
    let source = Source::new("x\u{feff}\n").expect("a source");
    assert_eq!(source.start(), 0);
}

#[test]
fn a_span_reports_its_bounds_and_length() {
    let span = Span::new(2, 5);
    assert_eq!((span.start(), span.end(), span.len()), (2, 5, 3));
    assert!(!span.is_empty());
    assert!(Span::empty(4).is_empty());
    assert_eq!(format!("{span:?}"), "2..5");
    assert_eq!(Range::<usize>::from(span), 2..5);
}

#[test]
#[should_panic(expected = "a span ends at or after its start")]
fn a_span_that_ends_before_it_starts_panics() {
    let _ = Span::new(5, 2);
}

#[test]
fn lines_end_at_line_feed_carriage_return_or_both() {
    let text = "a\nb\r\nc\rd";
    let index = LineIndex::new(text);
    assert_eq!(index.line_count(), 4);
    let positions: Vec<Position> = [0, 2, 5, 7]
        .iter()
        .map(|&offset| index.position(text, offset))
        .collect();
    let lines: Vec<u32> = positions.iter().map(|position| position.line).collect();
    assert_eq!(lines, [1, 2, 3, 4]);
}

#[test]
fn a_column_counts_characters_not_bytes() {
    // `蛇` is three bytes, so the `=` at byte 4 is the third character.
    let text = "蛇 = 1\n";
    let index = LineIndex::new(text);
    assert_eq!(index.position(text, 4), Position { line: 1, column: 2 });
}

#[test]
fn text_ending_with_a_newline_has_an_empty_last_line() {
    let text = "x\n";
    let index = LineIndex::new(text);
    assert_eq!(index.line_count(), 2);
    assert_eq!(index.position(text, 2), Position { line: 2, column: 0 });
}

fn cursor_of(text: &str) -> Cursor<'_> {
    Cursor::new(&Source::new(text).expect("a source"))
}

#[test]
fn a_cursor_adds_a_newline_of_zero_width_when_the_text_lacks_one() {
    let mut cursor = cursor_of("x");
    assert_eq!(cursor.bump(), 'x');
    assert!(cursor.at_newline());
    assert!(!cursor.is_at_end());
    assert_eq!(cursor.bump(), '\n');
    assert_eq!(cursor.position(), 1);
    assert!(cursor.is_at_end());
    assert_eq!(cursor.line(), 2);
}

#[test]
fn a_cursor_adds_no_newline_after_a_final_newline_or_to_empty_text() {
    for text in ["x\n", "x\r", "x\r\n", ""] {
        let mut cursor = cursor_of(text);
        while !cursor.is_at_end() {
            cursor.bump();
        }
        assert_eq!(cursor.position() as usize, text.len(), "{text:?}");
    }
}

#[test]
fn a_cursor_counts_carriage_return_and_line_feed_as_one_line() {
    let mut cursor = cursor_of("a\r\nb\rc\nd");
    let mut lines = Vec::new();
    while !cursor.is_at_end() {
        cursor.bump();
        lines.push(cursor.line());
    }
    assert_eq!(cursor.line(), 5);
    assert_eq!(lines[..4], [1, 1, 2, 2]);
}

#[test]
fn a_cursor_reads_one_newline_of_each_form() {
    let mut cursor = cursor_of("\r\n\r\n\nx");
    assert!(cursor.eat_newline());
    assert_eq!(cursor.position(), 2);
    assert!(cursor.eat_newline());
    assert!(cursor.eat_newline());
    assert!(!cursor.eat_newline());
    assert_eq!(cursor.first(), 'x');
}

#[test]
fn a_cursor_past_the_end_gives_the_end_marker_and_stays() {
    let mut cursor = cursor_of("ab\n");
    assert_eq!(cursor.nth(3), '\0');
    for _ in 0..5 {
        cursor.bump();
    }
    assert_eq!(cursor.first(), '\0');
    assert_eq!(cursor.position(), 3);
}

#[test]
fn a_cursor_reads_while_a_predicate_holds_and_slices_what_it_read() {
    let mut cursor = cursor_of("abc1 rest");
    cursor.eat_while(char::is_alphabetic);
    assert_eq!(cursor.text_from(0), "abc");
    assert_eq!(cursor.span_from(1), Span::new(1, 3));
    assert_eq!(cursor.rest(), "1 rest");
    assert!(cursor.eat('1'));
    assert!(!cursor.eat('1'));
    assert_eq!(cursor.second(), 'r');
}

#[test]
fn reading_while_a_predicate_holds_stops_where_it_fails_or_at_the_end() {
    // The predicate also accepts the end marker, which reading cannot pass.
    let not_x = |character: char| character != 'x';
    let mut cursor = cursor_of("abxcd\n");
    cursor.eat_while(not_x);
    assert_eq!(cursor.position(), 2);
    cursor.bump();
    cursor.eat_while(not_x);
    assert!(cursor.is_at_end());
    assert_eq!(cursor.position(), 6);
}

#[test]
fn a_cursor_looks_past_non_ascii_characters_and_the_implicit_newline() {
    let cursor = cursor_of("é€");
    assert_eq!(
        (
            cursor.first(),
            cursor.second(),
            cursor.nth(2),
            cursor.nth(3)
        ),
        ('é', '€', '\n', '\0')
    );
}

#[test]
fn a_cursor_gives_the_spans_of_the_characters_around_it() {
    let mut cursor = cursor_of("é€x");
    assert_eq!(cursor.previous_span(), Span::empty(0));
    assert_eq!(cursor.next_span(), Span::new(0, 2));
    cursor.bump();
    assert_eq!(cursor.previous_span(), Span::new(0, 2));
    assert_eq!(cursor.next_span(), Span::new(2, 5));
    cursor.bump();
    cursor.bump();
    assert_eq!(cursor.previous_span(), Span::new(5, 6));
    assert_eq!(cursor.next_span(), Span::empty(6));
}

#[test]
fn the_end_of_a_line_is_its_newline_or_the_end_of_the_text() {
    for (text, end) in [
        ("ab\ncd", 2),
        ("ab\r\ncd", 2),
        ("ab\rcd", 2),
        ("ab", 2),
        ("", 0),
    ] {
        assert_eq!(cursor_of(text).end_of_line(), end, "{text:?}");
    }
    let mut cursor = cursor_of("ab\ncd");
    cursor.eat_line();
    assert!(cursor.eat_newline());
    assert_eq!(cursor.end_of_line(), 5);
}
