//! Tests of the state of an f-string or t-string; `lexer/tests.rs` checks the tokens it gives.

use super::{InterpolatedKind, Interpolation, LiteralEnd};
use crate::diagnostics::{Diagnostic, DiagnosticKind};
use crate::source::{Cursor, Source};
use crate::strings::Quotes;

fn literal(
    text: &str,
    interpolation: &mut Interpolation,
) -> (LiteralEnd, String, Vec<DiagnosticKind>) {
    let source = Source::new(text).expect("a source");
    let mut cursor = Cursor::new(&source);
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let end = interpolation.scan_literal(&mut cursor, &mut diagnostics);
    let kinds = diagnostics.iter().map(Diagnostic::kind).collect();
    (end, cursor.text_from(0).to_owned(), kinds)
}

fn f_string(quotes: Quotes) -> Interpolation {
    Interpolation::new(InterpolatedKind::FString, quotes, false, 0)
}

#[test]
fn literal_text_keeps_doubled_braces_and_stops_at_a_field_or_the_quotes() {
    let cases = [
        ("abc\"", LiteralEnd::Quotes, "abc"),
        ("a{{b}}c\"", LiteralEnd::Quotes, "a{{b}}c"),
        ("a{x}\"", LiteralEnd::Field, "a"),
        ("a}x\"", LiteralEnd::Field, "a"),
        ("\\N{BULLET} x\"", LiteralEnd::Quotes, "\\N{BULLET} x"),
        ("a\\\"b\"", LiteralEnd::Quotes, "a\\\"b"),
        ("a\\\nb\"", LiteralEnd::Quotes, "a\\\nb"),
    ];
    for (text, end, read) in cases {
        let mut interpolation = f_string(Quotes::Double);
        assert_eq!(
            literal(text, &mut interpolation),
            (end, read.to_owned(), vec![]),
            "{text:?}"
        );
    }
}

#[test]
fn a_backslash_before_a_brace_warns_unless_the_string_is_raw() {
    let mut plain = f_string(Quotes::Double);
    let warning = vec![DiagnosticKind::InvalidEscapeBeforeBrace('{')];
    assert_eq!(
        literal("a\\{x}\"", &mut plain),
        (LiteralEnd::Field, "a\\".to_owned(), warning)
    );
    let mut raw = Interpolation::new(InterpolatedKind::FString, Quotes::Double, true, 0);
    assert_eq!(
        literal("a\\{x}\"", &mut raw),
        (LiteralEnd::Field, "a\\".to_owned(), vec![])
    );
    let mut raw_name = Interpolation::new(InterpolatedKind::FString, Quotes::Double, true, 0);
    assert_eq!(
        literal("\\N{x}\"", &mut raw_name),
        (LiteralEnd::Field, "\\N".to_owned(), vec![])
    );
}

#[test]
fn a_newline_ends_a_single_quoted_string_but_not_a_triple_quoted_one() {
    let mut single = f_string(Quotes::Double);
    let unterminated = DiagnosticKind::UnterminatedInterpolatedString {
        kind: InterpolatedKind::FString,
        triple_quoted: false,
        detected_at_line: 1,
    };
    assert_eq!(
        literal("ab\ncd\"", &mut single),
        (
            LiteralEnd::Unterminated,
            "ab".to_owned(),
            vec![unterminated]
        )
    );
    let mut triple = f_string(Quotes::TripleDouble);
    assert_eq!(
        literal("ab\ncd\"\"\"", &mut triple),
        (LiteralEnd::Quotes, "ab\ncd".to_owned(), vec![])
    );
}

#[test]
fn a_field_opens_at_its_brace_and_closes_back_to_literal_text() {
    let mut interpolation = f_string(Quotes::Double);
    assert_eq!(literal("{x}\"", &mut interpolation).0, LiteralEnd::Field);
    assert!(interpolation.in_field() && !interpolation.in_literal());
    interpolation.open_bracket();
    assert!(interpolation.colon_starts_format_specifier());
    interpolation.open_bracket();
    assert!(!interpolation.colon_starts_format_specifier());
    interpolation.close_bracket(']');
    assert!(interpolation.in_field());
    interpolation.close_bracket('}');
    assert!(interpolation.in_literal() && !interpolation.in_field());
    assert_eq!(interpolation.open_brackets(), 0);
}

#[test]
fn in_a_format_specifier_a_brace_always_opens_a_nested_field() {
    let mut interpolation = f_string(Quotes::Double);
    literal("{", &mut interpolation);
    interpolation.open_bracket();
    interpolation.start_format_specifier();
    assert_eq!(
        literal(">10{{w}}\"", &mut interpolation),
        (LiteralEnd::Field, ">10".to_owned(), vec![])
    );
}

#[test]
fn a_newline_is_text_in_a_triple_quoted_format_specifier_and_an_error_in_a_single_quoted_one() {
    let mut triple = f_string(Quotes::TripleDouble);
    literal("{", &mut triple);
    triple.open_bracket();
    triple.start_format_specifier();
    assert_eq!(
        literal(">10\n}\"\"\"", &mut triple),
        (LiteralEnd::Field, ">10\n".to_owned(), vec![])
    );
    let mut single = f_string(Quotes::Double);
    literal("{", &mut single);
    single.open_bracket();
    single.start_format_specifier();
    let newline = vec![DiagnosticKind::NewlineInFormatSpecifier(
        InterpolatedKind::FString,
    )];
    assert_eq!(
        literal(">10\n}\"", &mut single),
        (LiteralEnd::Field, ">10".to_owned(), newline)
    );
}

#[test]
fn the_fourth_nested_field_is_refused() {
    let mut interpolation = f_string(Quotes::Double);
    let mut found = Vec::new();
    for _ in 0..4 {
        let (_, _, diagnostics) = literal("{x}\"", &mut interpolation);
        interpolation.open_bracket();
        interpolation.start_format_specifier();
        found.extend(diagnostics);
    }
    assert_eq!(
        found,
        [DiagnosticKind::ExpressionsNestedTooDeeply(
            InterpolatedKind::FString
        )]
    );
}

#[test]
fn closing_the_fields_returns_to_literal_text() {
    let mut interpolation = f_string(Quotes::Double);
    literal("{", &mut interpolation);
    interpolation.open_bracket();
    interpolation.open_bracket();
    assert_eq!(
        (
            interpolation.open_brackets(),
            interpolation.innermost_field()
        ),
        (2, 0)
    );
    interpolation.close_fields();
    assert!(interpolation.in_literal() && !interpolation.in_field());
    assert_eq!(interpolation.open_brackets(), 0);
}

#[test]
fn each_kind_is_named_by_its_prefix_letter() {
    assert_eq!(
        (
            InterpolatedKind::FString.letter(),
            InterpolatedKind::TString.letter()
        ),
        ('f', 't')
    );
}

#[test]
fn outside_a_field_no_colon_or_bracket_belongs_to_one() {
    let mut interpolation = f_string(Quotes::Double);
    assert!(!interpolation.colon_starts_format_specifier());
    assert!(!interpolation.closes_field_brace());
    interpolation.close_bracket('}');
    assert!(interpolation.in_literal() && interpolation.open_brackets() == 0);
}

#[test]
fn a_brace_closed_inside_a_field_keeps_the_field_open() {
    let mut interpolation = f_string(Quotes::Double);
    literal("{", &mut interpolation);
    interpolation.open_bracket();
    interpolation.open_bracket();
    interpolation.close_bracket('}');
    assert!(interpolation.in_field());
    interpolation.close_bracket('}');
    assert!(!interpolation.in_field());
}
