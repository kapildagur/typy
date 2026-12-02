#[path = "tests/calc.rs"]
#[rustfmt::skip]
mod calc;

use std::hash::Hasher;

use typy_lexer::{Operator, Source, Span, Token, TokenKind, tokenize};

use super::memo::MarkHasher;
use super::{Mark, MarkMap, Parser, Raised, reading, terminals};
use crate::errors::{ErrorClass, SyntaxError};
use crate::tokens::grammar_tokens;
use crate::{ParseOptions, parse_module};

/// The line that turns `<>` into the inequality operator.
const BARRY: &str = "from __future__ import barry_as_FLUFL\n";

/// Returns a parser of `text` whose rules keep `Memo`.
fn parser_of<Memo: Default>(text: &str) -> Parser<'_, Memo> {
    let source = Source::new(text).expect("a source");
    Parser::new(
        text,
        grammar_tokens(text, tokenize(&source).tokens(), false),
    )
}

/// Returns a parser of `text` that reads no grammar: its memo is empty.
fn reader(text: &str) -> Parser<'_, ()> {
    parser_of(text)
}

/// Parses `text` with the calculator as CPython parses: a first pass, and a second with the
/// `invalid_` rules when the first fails without an error.
fn calculate(text: &str) -> (Option<i64>, Option<Raised>) {
    let mut parser: Parser<'_, calc::Memo> = parser_of(text);
    let value = parser.rule_start();
    if value.is_some() || parser.failed() {
        return (value, parser.take_raised());
    }
    parser.restart(true);
    let value = parser.rule_start();
    (value, parser.take_raised())
}

/// Returns the error `parse_module` reports for `text`.
fn parse_error(text: &str) -> SyntaxError {
    let source = Source::new(text).expect("a source");
    parse_module(&source, ParseOptions::default()).expect_err("an error")
}

/// Returns the texts of the tokens read one after another from `text`, once
/// `barry_as_FLUFL` is read.
fn read_after_barry(text: &str) -> Vec<&str> {
    let mut parser = reader(text);
    parser.barry_as_bdfl = true;
    let mut read = Vec::new();
    while let Some(token) = parser.next_if(|kind, _| kind != TokenKind::EndOfFile) {
        read.push(parser.text(token));
    }
    read
}

/// Returns the position of the first token of `kind` in `parser`.
fn first_of_kind<Memo>(parser: &Parser<'_, Memo>, kind: TokenKind) -> Mark {
    parser
        .tokens()
        .iter()
        .position(|token| token.kind() == kind)
        .expect("a token of the kind")
}

/// Alternatives whose memo lists the alternatives that ran.
impl Parser<'_, Vec<&'static str>> {
    /// Raises an error and fails, as an action's error does.
    fn raising(&mut self, _cut: &mut bool) -> Option<()> {
        self.memo.push("raising");
        self.raise("raised", Span::empty(0));
        None
    }

    fn reading(&mut self, _cut: &mut bool) -> Option<()> {
        self.memo.push("reading");
        self.kind(terminals::name).map(|_| ())
    }
}

/// The memo of `names`.
#[derive(Debug, Default)]
struct Names {
    names: MarkMap<(Option<usize>, Mark)>,
}

/// `names: names NAME | NAME`, a left-recursive rule that counts the names it reads and
/// raises at the name `stop`, written as the generator writes a rule.
impl Parser<'_, Names> {
    fn rule_names(&mut self) -> Option<usize> {
        self.nested(|parser| parser.grow(|memo| &mut memo.names, Self::rule_names_body))
    }

    fn rule_names_body(&mut self) -> Option<usize> {
        self.first_of(&[Self::more_names, Self::one_name])
    }

    fn more_names(&mut self, _cut: &mut bool) -> Option<usize> {
        let count = self.rule_names()?;
        let name = self.kind(terminals::name)?;
        if self.text(name) == "stop" {
            self.raise("raised", name.span());
        }
        Some(count + 1)
    }

    fn one_name(&mut self, _cut: &mut bool) -> Option<usize> {
        self.kind(terminals::name).map(|_| 1)
    }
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
fn an_alternative_whose_items_match_commits_even_where_its_action_gives_no_value() {
    assert_eq!(calculate("even(4)"), (Some(4), None));
    assert_eq!(calculate("odd(3)"), (Some(-3), None));
    // The action of `"even" '(' expression ')'` gives no value for 3, and the rule tries
    // no later alternative, as pegen's rule returns what the action gives.
    assert_eq!(calculate("even(3)"), (None, None));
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
fn no_alternative_is_tried_once_an_error_is_raised() {
    let mut parser = parser_of::<Vec<&'static str>>("a\n");
    assert_eq!(parser.first_of(&[Parser::raising, Parser::reading]), None);
    assert_eq!(parser.memo, ["raising"]);
}

#[test]
fn one_or_more_fails_once_an_error_is_raised() {
    let mut parser = reader("a b c\n");
    let names = parser.repeat1(|parser| {
        let name = parser.kind(terminals::name)?;
        if parser.text(name) == "b" {
            parser.raise("raised", name.span());
        }
        Some(name)
    });
    assert_eq!(names, None);
}

#[test]
fn a_left_recursive_rule_grows_while_it_reads_more_and_fails_once_an_error_is_raised() {
    assert_eq!(parser_of::<Names>("a b c\n").rule_names(), Some(3));
    let mut parser = parser_of::<Names>("a b stop\n");
    assert_eq!(parser.rule_names(), None);
    assert!(parser.failed());
}

#[test]
fn a_memoized_rule_fetches_the_token_it_starts_at_as_cpython_looks_for_its_memo_there() {
    let mut parser = parser_of::<Names>("a b c\n");
    assert!(parser.kind(terminals::name).is_some());
    assert_eq!(parser.furthest(), 0);
    assert_eq!(parser.memoized(|memo| &mut memo.names, |_| None), None);
    assert_eq!(parser.furthest(), 1);
    assert!(parser.kind(terminals::name).is_some());
    assert_eq!(parser.grow(|memo| &mut memo.names, |_| None), None);
    assert_eq!(parser.furthest(), 2);
}

#[test]
fn the_engine_tracks_spans_the_furthest_token_and_the_first_error() {
    let mut parser = reader("a b");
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
fn each_token_carries_the_number_of_brackets_open_after_it() {
    let parser = reader("f(a[b], {c})\n");
    let depths: Vec<u32> = (0..parser.tokens().len())
        .map(|mark| parser.bracket_depth(mark))
        .collect();
    assert_eq!(depths, [0, 1, 1, 2, 2, 1, 1, 2, 2, 1, 0, 0, 0]);
}

#[test]
fn an_error_at_a_token_without_a_column_is_placed_before_where_the_tokenizer_stands() {
    for (text, kind, place) in [
        ("  x\n", TokenKind::Indent, Span::empty(1)),
        ("if x:\n    @d\ny\n", TokenKind::Dedent, Span::empty(13)),
        ("class C:\n    @d\n\n\n", TokenKind::Dedent, Span::empty(17)),
        ("for x in y:\n", TokenKind::EndOfFile, Span::empty(11)),
        ("for x in y:\r\n", TokenKind::EndOfFile, Span::empty(11)),
        ("for x in y:\r", TokenKind::EndOfFile, Span::empty(11)),
        ("for x in y:", TokenKind::EndOfFile, Span::empty(11)),
    ] {
        let parser = reader(text);
        let mark = first_of_kind(&parser, kind);
        assert_eq!(parser.error_span(mark), place, "{text:?}");
    }
    let parser = reader("x = 1\n");
    assert_eq!(
        parser.error_span(1),
        Span::new(2, 3),
        "a token with a column"
    );
}

#[test]
fn an_error_naming_a_token_without_a_column_is_placed_at_the_start_of_its_line() {
    for (text, kind, place) in [
        ("@foo\n", TokenKind::EndOfFile, Span::empty(0)),
        ("@foo", TokenKind::EndOfFile, Span::empty(0)),
        ("@foo\n\n", TokenKind::EndOfFile, Span::empty(5)),
        ("x = 1\r\n@foo\r\n", TokenKind::EndOfFile, Span::empty(7)),
        ("if x:\n    @d\ny\n", TokenKind::Dedent, Span::empty(13)),
        ("  x\n", TokenKind::Indent, Span::empty(0)),
    ] {
        let parser = reader(text);
        let mark = first_of_kind(&parser, kind);
        assert_eq!(parser.token_place(mark), place, "{text:?}");
    }
    let parser = reader("x = 1\n");
    assert_eq!(
        parser.token_place(1),
        Span::new(2, 3),
        "a token with a column"
    );
}

#[test]
fn an_indentation_error_at_the_end_of_the_input_is_placed_as_cpython_places_it() {
    for (text, message, place) in [
        (
            "for x in y:\r\n",
            "expected an indented block after 'for' statement on line 1",
            Span::empty(11),
        ),
        ("class C:\n    @d", "unexpected unindent", Span::empty(15)),
        (
            "class C:\r\n    @d\r\n",
            "unexpected unindent",
            Span::empty(16),
        ),
    ] {
        let error = parse_error(text);
        assert_eq!(error.class(), ErrorClass::IndentationError, "{text:?}");
        assert_eq!(error.message(), message, "{text:?}");
        assert_eq!(error.place(), Some(place), "{text:?}");
    }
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
fn after_barry_as_flufl_the_operators_after_a_diamond_are_read_as_cpython_reads_them() {
    for (text, read) in [
        ("a <> b\n", vec!["a", "<>", "b", "\n"]),
        ("a <>= b\n", vec!["a", "<>", "=", "b", "\n"]),
        ("a <>== b\n", vec!["a", "<>", "==", "b", "\n"]),
        ("a <>> b\n", vec!["a", "<>", ">", "b", "\n"]),
        ("a <>>= b\n", vec!["a", "<>", ">=", "b", "\n"]),
        ("a <>>>= b\n", vec!["a", "<>", ">>=", "b", "\n"]),
        ("a <><> b\n", vec!["a", "<>", "<>", "b", "\n"]),
        ("a <>.5\n", vec!["a", "<>", ".5", "\n"]),
        ("a < > b\n", vec!["a", "<", ">", "b", "\n"]),
    ] {
        assert_eq!(read_after_barry(text), read, "{text:?}");
    }
}

#[test]
fn the_tokens_after_a_diamond_keep_the_positions_the_lexer_gave_them() {
    let mut parser = reader("a <>>>= b\n");
    let tokens = parser.tokens().len();
    parser.barry_as_bdfl = true;
    assert!(parser.kind(terminals::name).is_some());
    assert!(parser.literal("<").is_none(), "the `<` is part of `<>`");
    assert!(parser.literal("!=").is_some());
    assert!(parser.literal(">>=").is_some());
    assert_eq!(parser.mark(), 4, "the position of `b`");
    assert_eq!(parser.span_from(1), Span::new(2, 7));
    assert_eq!(parser.tokens().len(), tokens);
}

#[test]
fn a_less_than_fetched_before_barry_as_flufl_stays_a_less_than() {
    let mut parser = reader("a <> b\n");
    assert!(parser.kind(terminals::name).is_some());
    assert!(parser.literal("==").is_none(), "looks at the `<`");
    parser.barry_as_bdfl = true;
    assert!(parser.literal("!=").is_none());
    assert!(parser.literal("<").is_some());
    assert!(parser.literal(">").is_some());
}

#[test]
fn after_barry_as_flufl_a_diamond_is_no_less_than_and_raises_no_error_of_its_own() {
    let text = format!("{BARRY}1 <>\n");
    let error = parse_error(&text);
    assert_eq!(error.message(), "invalid syntax");
    assert_eq!(error.place(), Some(Span::new(42, 43)), "the NEWLINE");
    let text = format!("{BARRY}a <>= b\n");
    let error = parse_error(&text);
    assert_eq!(error.message(), "invalid syntax");
    assert_eq!(
        error.place(),
        Some(Span::new(42, 43)),
        "the `=` after the `<>`"
    );
}

#[test]
fn past_the_last_token_the_end_marker_is_read_again() {
    let mut parser = reader("a");
    parser.barry_as_bdfl = true;
    let kinds: Vec<TokenKind> = (0..5)
        .filter_map(|_| parser.next_if(|_, _| true))
        .map(|token| token.kind())
        .collect();
    assert_eq!(
        kinds,
        [
            TokenKind::Name,
            TokenKind::Newline,
            TokenKind::EndOfFile,
            TokenKind::EndOfFile,
            TokenKind::EndOfFile
        ]
    );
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

/// Returns the start of the innermost f-string or t-string open after `mark` by scanning
/// back to the start of its logical line, as the parser once found it.
fn string_open_by_scan(tokens: &[Token], mark: Mark) -> Option<Mark> {
    let mut depth = 0_usize;
    for position in (0..=mark).rev() {
        match tokens[position].kind() {
            TokenKind::FStringEnd | TokenKind::TStringEnd => depth += 1,
            TokenKind::FStringStart(..) | TokenKind::TStringStart(..) => {
                if depth == 0 {
                    return Some(position);
                }
                depth -= 1;
            }
            TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent => return None,
            _ => {}
        }
    }
    None
}

#[test]
fn the_index_of_open_strings_finds_what_a_scan_back_finds() {
    let kind_of = |text: &str| {
        let source = Source::new(text).expect("a source");
        tokenize(&source).tokens()[0].kind()
    };
    let kinds = [
        kind_of("f''"),
        TokenKind::FStringEnd,
        kind_of("t''"),
        TokenKind::TStringEnd,
        TokenKind::Name,
        TokenKind::Newline,
        TokenKind::Indent,
        TokenKind::Dedent,
    ];
    // A linear congruential generator gives the same sequences on every run.
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    for _ in 0..2000 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        let length = 1 + (state >> 59) as usize;
        let tokens: Vec<Token> = (0..length)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                Token::new(kinds[(state >> 61) as usize], Span::empty(0))
            })
            .collect();
        for (mark, open) in reading::open_strings(&tokens).into_iter().enumerate() {
            assert_eq!(
                open,
                string_open_by_scan(&tokens, mark),
                "{:?} at {mark}",
                tokens.iter().map(Token::kind).collect::<Vec<_>>()
            );
        }
    }
}
