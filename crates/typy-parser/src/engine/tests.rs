#[path = "tests/calc.rs"]
#[rustfmt::skip]
mod calc;

use std::hash::Hasher;

use typy_lexer::{Operator, Source, Span, TokenKind, tokenize};

use super::memo::MarkHasher;
use super::{Parser, Raised, terminals};
use crate::tokens::grammar_tokens;

/// Returns a parser of `text` that reads no grammar: its memo is empty.
fn reader(text: &str) -> Parser<'_, ()> {
    let source = Source::new(text).expect("a source");
    Parser::new(
        text,
        grammar_tokens(text, tokenize(&source).tokens(), false),
    )
}

/// Parses `text` with the calculator as CPython parses: a first pass, and a second with the
/// `invalid_` rules when the first fails without an error.
fn calculate(text: &str) -> (Option<i64>, Option<Raised>) {
    let source = Source::new(text).expect("a source");
    let tokens = grammar_tokens(text, tokenize(&source).tokens(), false);
    let mut parser: Parser<'_, calc::Memo> = Parser::new(text, tokens);
    let value = parser.rule_start();
    if value.is_some() || parser.failed() {
        return (value, parser.take_raised());
    }
    parser.restart(true);
    let value = parser.rule_start();
    (value, parser.take_raised())
}

#[test]
fn left_recursive_rules_associate_to_the_left_and_bind_by_precedence() {
    for (text, expected) in [
        ("1 + 2 * 3 - 4\n", 3),
        ("10 - 2 - 3", 5),
        ("2 * 3 * 4", 24),
        ("-2 * 3", -6),
    ] {
        assert_eq!(calculate(text), (Some(expected), None), "{text:?}");
    }
}

#[test]
fn a_cut_commits_to_its_alternative_and_a_forced_item_raises_where_it_is_missing() {
    assert_eq!(calculate("(1 + 2) * 3"), (Some(9), None));
    let (value, raised) = calculate("(1 + 2 3)");
    assert_eq!(value, None);
    let raised = raised.expect("an error");
    assert_eq!(raised.message, "expected ')'");
    assert_eq!(raised.span, Span::new(7, 8));
}

#[test]
fn soft_keywords_gathers_repetitions_and_optionals_read_their_items() {
    for (text, expected) in [
        ("largest(3, 9, 4)", 9),
        ("largest(5)", 5),
        ("[1 2 3]", 6),
        ("[]", 0),
        ("+7", 7),
        ("7\n\n", 7),
    ] {
        assert_eq!(calculate(text), (Some(expected), None), "{text:?}");
    }
}

#[test]
fn lookaheads_read_nothing() {
    assert_eq!(calculate("5"), (Some(5), None));
    assert_eq!(calculate("largest"), (None, None));
    assert_eq!(calculate("5 ."), (None, None));
}

#[test]
fn an_invalid_rule_runs_only_in_the_second_pass() {
    let (value, raised) = calculate("*3");
    assert_eq!(value, None);
    let raised = raised.expect("the invalid rule's error");
    assert_eq!(raised.message, "a factor cannot start with '*'");
    assert_eq!(raised.span, Span::new(0, 1));
}

#[test]
fn the_engine_tracks_spans_the_furthest_token_and_the_first_error() {
    let text = "a b";
    let source = Source::new(text).expect("a source");
    let tokens = grammar_tokens(text, tokenize(&source).tokens(), false);
    let mut parser: Parser<'_, ()> = Parser::new(text, tokens);
    assert_eq!(parser.span_from(0), Span::empty(0));
    let first = parser.kind(terminals::name).expect("a name");
    assert_eq!(parser.text(first), "a");
    assert!(parser.literal("b").is_none());
    assert!(parser.soft_keyword("b").is_some());
    assert_eq!(parser.span_from(0), Span::new(0, 3));
    assert!(parser.kind(terminals::number).is_none());
    assert!(parser.kind(terminals::string).is_none());
    assert!(parser.kind(terminals::indent).is_none());
    assert!(parser.kind(terminals::dedent).is_none());
    assert!(parser.kind(terminals::newline).is_some());
    assert_eq!(parser.furthest(), 2);
    assert!(parser.kind(terminals::end_marker).is_some());
    assert_eq!(parser.token_at(99).kind(), TokenKind::EndOfFile);
    parser.raise("first", Span::new(0, 1));
    parser.raise("second", Span::new(2, 3));
    assert!(parser.failed());
    assert_eq!(
        parser.take_raised().map(|raised| raised.message),
        Some("first".to_owned())
    );
}

#[test]
fn a_span_over_no_token_but_line_ends_is_empty_at_its_first_token() {
    let mut parser = reader("a \n");
    assert!(parser.kind(terminals::name).is_some());
    assert_eq!(
        parser.span_from(1),
        Span::empty(2),
        "nothing read from the mark"
    );
    assert!(parser.kind(terminals::newline).is_some());
    assert_eq!(parser.span_from(1), Span::empty(2), "only a NEWLINE read");
}

#[test]
fn a_lone_carriage_return_ends_a_line_as_cpython_s_tokenizer_reads_it() {
    let text = "a\rb\r\nc\nd";
    let parser = reader(text);
    let lines: Vec<u32> = ["a", "b", "c", "d"]
        .iter()
        .map(|name| {
            let offset = text.find(name).expect("a name");
            parser.line_number(u32::try_from(offset).expect("an offset"))
        })
        .collect();
    assert_eq!(lines, [1, 2, 3, 4]);
}

#[test]
fn after_barry_as_flufl_only_an_adjacent_less_and_greater_read_as_not_equal() {
    for (text, inequality) in [
        ("a <> b", Some(Span::new(2, 4))),
        ("a < b", None),
        ("a < > b", None),
    ] {
        let mut parser = reader(text);
        parser.barry_as_bdfl = true;
        assert!(parser.kind(terminals::name).is_some());
        let read = parser.literal("!=");
        assert_eq!(read.map(|token| token.span()), inequality, "{text:?}");
        if let Some(token) = read {
            assert_eq!(token.kind(), TokenKind::Operator(Operator::NotEqual));
        } else {
            assert_eq!(parser.mark(), 1, "{text:?} reads nothing");
        }
    }
}

#[test]
fn no_token_is_read_after_an_error_is_raised() {
    let mut parser = reader("a <> b");
    parser.barry_as_bdfl = true;
    assert!(parser.kind(terminals::name).is_some());
    parser.raise("first", Span::new(0, 1));
    assert!(parser.literal("!=").is_none());
    assert!(parser.literal("<").is_none());
    assert_eq!(parser.mark(), 1);
}

#[test]
fn a_mark_hashed_as_bytes_depends_on_each_byte_and_its_order() {
    let hash = |bytes: &[u8]| {
        let mut hasher = MarkHasher::default();
        hasher.write(bytes);
        hasher.finish()
    };
    assert_eq!(hash(&[1, 2]), hash(&[1, 2]));
    assert_ne!(hash(&[1, 2]), hash(&[2, 1]));
    assert_ne!(hash(&[1, 2]), hash(&[1, 3]));
}
