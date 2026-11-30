//! Tests of operators, their groups and the longest match.

use super::{Operator, OperatorGroup, scan};
use crate::source::{Cursor, Source};

fn scanned(text: &str) -> (Option<Operator>, u32) {
    let source = Source::new(text).expect("a source");
    let mut cursor = Cursor::new(&source);
    let operator = scan(&mut cursor);
    (operator, cursor.position())
}

#[test]
fn every_operator_is_read_whole_from_its_text() {
    for operator in Operator::ALL {
        let text = operator.text();
        assert_eq!(
            scanned(text),
            (Some(operator), u32::try_from(text.len()).unwrap_or(0)),
            "{text}"
        );
        assert_eq!(Operator::from_text(text), Some(operator));
    }
}

#[test]
fn every_operator_has_a_distinct_text() {
    let mut texts: Vec<&str> = Operator::ALL
        .iter()
        .map(|operator| operator.text())
        .collect();
    texts.sort_unstable();
    texts.dedup();
    assert_eq!(texts.len(), Operator::ALL.len());
}

#[test]
fn the_groups_are_those_of_the_language_reference() {
    let count = |group| {
        Operator::ALL
            .iter()
            .filter(|operator| operator.group() == group)
            .count()
    };
    assert_eq!(count(OperatorGroup::Arithmetic), 7);
    assert_eq!(count(OperatorGroup::Bitwise), 6);
    assert_eq!(count(OperatorGroup::Comparison), 6);
    assert_eq!(count(OperatorGroup::Assignment), 14);
    assert_eq!(count(OperatorGroup::EnclosingDelimiter), 6);
    assert_eq!(count(OperatorGroup::OtherDelimiter), 6);
    assert_eq!(count(OperatorGroup::Other), 3);
    assert_eq!(Operator::ColonEqual.group(), OperatorGroup::Assignment);
    assert_eq!(Operator::Exclamation.group(), OperatorGroup::OtherDelimiter);
    assert_eq!(Operator::Ellipsis.group(), OperatorGroup::Other);
}

#[test]
fn the_longest_operator_wins() {
    let cases = [
        ("**=x", Operator::DoubleStarEqual, 3),
        ("** x", Operator::DoubleStar, 2),
        ("//=", Operator::DoubleSlashEqual, 3),
        ("<<=", Operator::LeftShiftEqual, 3),
        (">>=", Operator::RightShiftEqual, 3),
        ("->x", Operator::Arrow, 2),
        ("-=", Operator::MinusEqual, 2),
        ("...", Operator::Ellipsis, 3),
        ("..", Operator::Dot, 1),
        ("!=", Operator::NotEqual, 2),
        ("!r", Operator::Exclamation, 1),
        (":=", Operator::ColonEqual, 2),
        ("===", Operator::EqualEqual, 2),
    ];
    for (text, operator, length) in cases {
        assert_eq!(scanned(text), (Some(operator), length), "{text}");
    }
}

#[test]
fn less_and_greater_together_are_two_operators() {
    assert_eq!(scanned("<>"), (Some(Operator::Less), 1));
}

#[test]
fn a_character_that_is_no_operator_is_not_read() {
    for text in ["$", "?", "`", "a", "\\", ""] {
        assert_eq!(scanned(text), (None, 0), "{text}");
    }
}

#[test]
fn only_opening_brackets_have_a_closing_bracket() {
    assert_eq!(
        Operator::LeftParenthesis.closing_bracket(),
        Some(Operator::RightParenthesis)
    );
    assert_eq!(
        Operator::LeftBracket.closing_bracket(),
        Some(Operator::RightBracket)
    );
    assert_eq!(
        Operator::LeftBrace.closing_bracket(),
        Some(Operator::RightBrace)
    );
    assert_eq!(Operator::RightBrace.closing_bracket(), None);
    assert_eq!(Operator::Plus.closing_bracket(), None);
}
