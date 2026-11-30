//! Tests of indentation, brackets and line joining.

use super::{
    Brackets, Indentation, IndentationChange, IndentationStack, MAX_OPEN_BRACKETS, OpenBracket,
    closing_of, join_lines, measure,
};
use crate::diagnostics::DiagnosticKind;
use crate::source::{Cursor, Source, Span};

fn measured(text: &str) -> (Indentation, Option<DiagnosticKind>, u32) {
    let source = Source::new(text).expect("a source");
    let mut cursor = Cursor::new(&source);
    let measured = measure(&mut cursor);
    (
        measured.indentation,
        measured.problem.map(|(kind, _)| kind),
        cursor.position(),
    )
}

const fn at(column: u32, alternate_column: u32) -> Indentation {
    Indentation {
        column,
        alternate_column,
    }
}

#[test]
fn indentation_counts_a_tab_to_the_next_multiple_of_eight_and_as_one() {
    let cases = [
        ("x", at(0, 0), 0),
        ("    x", at(4, 4), 4),
        ("\tx", at(8, 1), 1),
        ("  \tx", at(8, 3), 3),
        ("\t x", at(9, 2), 2),
        ("\t\tx", at(16, 2), 2),
        ("        \tx", at(16, 9), 9),
    ];
    for (text, indentation, end) in cases {
        assert_eq!(measured(text), (indentation, None, end), "{text:?}");
    }
}

#[test]
fn a_form_feed_sets_the_count_back_to_zero() {
    assert_eq!(measured("    \x0c  x"), (at(2, 2), None, 7));
}

#[test]
fn the_whitespace_before_a_backslash_decides_the_indentation() {
    assert_eq!(measured("  \\\n      x"), (at(2, 2), None, 10));
    assert_eq!(measured("\\\n   x"), (at(3, 3), None, 5));
}

#[test]
fn a_backslash_that_joins_no_lines_ends_the_indentation() {
    assert_eq!(measured("  \\x"), (at(2, 2), None, 2));
}

#[test]
fn a_backslash_that_joins_the_last_line_to_nothing_is_an_unexpected_end() {
    assert_eq!(
        measured("  \\\n").1,
        Some(DiagnosticKind::UnexpectedEndOfFile)
    );
}

#[test]
fn joining_lines_reads_the_backslash_and_one_newline() {
    let source = Source::new("\\\r\nx").expect("a source");
    let mut cursor = Cursor::new(&source);
    assert_eq!(join_lines(&mut cursor), Ok(()));
    assert_eq!(cursor.first(), 'x');
}

fn change(indent: bool, dedents: u32, problem: Option<DiagnosticKind>) -> IndentationChange {
    IndentationChange {
        indent,
        dedents,
        problem,
    }
}

#[test]
fn a_deeper_line_opens_one_block_and_a_shallower_one_closes_each_it_passes() {
    let mut stack = IndentationStack::new();
    assert_eq!(stack.apply(at(0, 0)), change(false, 0, None));
    assert_eq!(stack.apply(at(4, 4)), change(true, 0, None));
    assert_eq!(stack.apply(at(8, 8)), change(true, 0, None));
    assert_eq!(stack.apply(at(8, 8)), change(false, 0, None));
    assert_eq!(stack.depth(), 2);
    assert_eq!(stack.apply(at(0, 0)), change(false, 2, None));
    assert_eq!(stack.depth(), 0);
}

#[test]
fn a_dedent_to_a_column_no_block_starts_at_is_inconsistent() {
    let mut stack = IndentationStack::new();
    stack.apply(at(4, 4));
    assert_eq!(
        stack.apply(at(2, 2)),
        change(false, 1, Some(DiagnosticKind::InconsistentDedent))
    );
}

#[test]
fn indentation_that_depends_on_the_worth_of_a_tab_is_refused() {
    let tab_error = Some(DiagnosticKind::InconsistentTabs);
    let mut equal = IndentationStack::new();
    equal.apply(at(8, 1));
    assert_eq!(equal.apply(at(8, 8)), change(false, 0, tab_error));
    let mut deeper = IndentationStack::new();
    deeper.apply(at(4, 4));
    assert_eq!(deeper.apply(at(8, 1)), change(true, 0, tab_error));
    let mut shallower = IndentationStack::new();
    shallower.apply(at(8, 1));
    shallower.apply(at(16, 2));
    assert_eq!(shallower.apply(at(8, 8)), change(false, 1, tab_error));
}

#[test]
fn the_hundredth_level_of_indentation_is_refused_and_opens_no_block() {
    let mut stack = IndentationStack::new();
    for level in 1..=99 {
        assert_eq!(
            stack.apply(at(level, level)),
            change(true, 0, None),
            "level {level}"
        );
    }
    assert_eq!(
        stack.apply(at(100, 100)),
        change(false, 0, Some(DiagnosticKind::TooManyIndentationLevels))
    );
    assert_eq!(stack.close_all(), 99);
    assert_eq!(stack.depth(), 0);
}

fn bracket(character: char, start: u32) -> OpenBracket {
    OpenBracket {
        character,
        span: Span::new(start, start + 1),
        line: 1,
    }
}

#[test]
fn brackets_open_and_close_innermost_first() {
    let mut brackets = Brackets::default();
    assert!(brackets.is_empty());
    brackets.open(bracket('(', 0)).expect("room");
    brackets.open(bracket('[', 1)).expect("room");
    brackets.open(bracket('{', 2)).expect("room");
    assert_eq!(brackets.innermost().map(|open| open.character), Some('{'));
    assert_eq!(
        brackets.opened_inside(2, 0).map(|open| open.character),
        Some('[')
    );
    assert_eq!(brackets.opened_inside(4, 0), None);
    assert_eq!(brackets.close().map(|open| open.character), Some('{'));
    brackets.close_innermost(5);
    assert!(brackets.is_empty());
    brackets.open(bracket('(', 3)).expect("room");
    brackets.clear();
    assert!(brackets.close().is_none());
}

#[test]
fn the_two_hundred_and_first_bracket_is_refused() {
    let mut brackets = Brackets::default();
    for start in 0..MAX_OPEN_BRACKETS {
        brackets
            .open(bracket('(', u32::try_from(start).unwrap_or(0)))
            .expect("room");
    }
    assert_eq!(
        brackets.open(bracket('(', 200)),
        Err(DiagnosticKind::TooManyNestedBrackets)
    );
}

#[test]
fn each_opening_bracket_has_its_closing_bracket() {
    assert_eq!(
        [closing_of('('), closing_of('['), closing_of('{')],
        [')', ']', '}']
    );
}

#[test]
fn only_the_first_backslash_in_the_indentation_decides_it() {
    assert_eq!(measured("  \\\n    \\\n   x"), (at(2, 2), None, 13));
}
