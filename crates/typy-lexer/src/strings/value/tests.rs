use super::{StringValue, decode_interpolated_text, decode_string};
use crate::diagnostics::{Diagnostic, DiagnosticKind, EscapeProblem, Severity};
use crate::source::Span;
use crate::strings::Text;

fn value(text: &str) -> StringValue {
    let (value, diagnostics) = decode_string(text, 0).into_parts();
    assert!(diagnostics.is_empty(), "{text}: {diagnostics:?}");
    value
}

fn text(value: &str) -> StringValue {
    StringValue::Text(Text::from(value))
}

#[test]
fn each_prefix_and_quote_gives_its_value() {
    for (literal, expected) in [
        ("'a\\tb'", text("a\tb")),
        ("\"a\"", text("a")),
        ("u'a'", text("a")),
        ("r'a\\tb'", text("a\\tb")),
        ("R'a\r\nb'", text("a\nb")),
        ("'''a\nb'''", text("a\nb")),
        ("\"\"\"\"\"\"", text("")),
        ("''", text("")),
        ("b'\\x41'", StringValue::Bytes(b"A".to_vec())),
        ("Rb'\\x41\r\n'", StringValue::Bytes(b"\\x41\n".to_vec())),
    ] {
        assert_eq!(value(literal), expected, "{literal}");
    }
}

#[test]
fn a_warning_is_placed_at_its_escape_and_an_error_at_the_literal() {
    let decoded = decode_string("b'a\\q'", 10);
    assert_eq!(
        decoded.diagnostics(),
        [Diagnostic::new(
            DiagnosticKind::InvalidEscapeSequence('q'),
            Span::new(13, 15)
        )]
    );
    let decoded = decode_string("'\\x4'", 10);
    let [error] = decoded.diagnostics() else {
        panic!("one error, found {:?}", decoded.diagnostics());
    };
    assert_eq!(error.span(), Span::new(10, 15));
    assert_eq!(
        error.kind(),
        DiagnosticKind::InvalidUnicodeEscape {
            problem: EscapeProblem::Truncated('x'),
            start: 0,
            end: 3
        }
    );
    assert_eq!(decoded.value(), &text(""));
}

#[test]
fn a_non_ascii_character_in_bytes_is_refused_raw_or_not() {
    for literal in ["b'\u{e9}'", "rb'\u{e9}'"] {
        let decoded = decode_string(literal, 0);
        assert_eq!(decoded.value(), &StringValue::Bytes(Vec::new()));
        let kinds: Vec<DiagnosticKind> =
            decoded.diagnostics().iter().map(Diagnostic::kind).collect();
        assert_eq!(kinds, [DiagnosticKind::NonAsciiBytes], "{literal}");
        assert_eq!(decoded.diagnostics()[0].severity(), Severity::Error);
    }
}

#[test]
fn text_that_is_no_literal_gives_a_value_and_no_panic() {
    for literal in ["", "'", "b", "\u{e9}", "''''", "\u{20ac}'x'"] {
        let _ = decode_string(literal, 0);
    }
}

fn interpolated(text: &str, raw: bool) -> (Option<String>, Vec<(DiagnosticKind, Span)>) {
    let (value, diagnostics) = decode_interpolated_text(text, 100, raw).into_parts();
    let diagnostics = diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.kind(), diagnostic.span()))
        .collect();
    (value.as_str().map(str::to_owned), diagnostics)
}

#[test]
fn doubled_braces_are_one_brace_raw_or_not() {
    assert_eq!(
        interpolated("a{{b}}c", false),
        (Some("a{b}c".to_owned()), vec![])
    );
    assert_eq!(
        interpolated("a\\q{{\r\n", true),
        (Some("a\\q{\n".to_owned()), vec![])
    );
    assert_eq!(
        interpolated("\\N{BOM}{{", false).0,
        Some("\u{feff}{".to_owned())
    );
    // The lexer never gives a lone brace as literal text; decoded alone, it stays.
    assert_eq!(interpolated("a{b}c", false).0, Some("a{b}c".to_owned()));
}

#[test]
fn each_piece_warns_about_its_first_invalid_escape_but_a_brace() {
    let warning = |character, start| {
        (
            DiagnosticKind::InvalidEscapeSequence(character),
            Span::new(start, start + 2),
        )
    };
    assert_eq!(
        interpolated("\\q\\w{{\\e", false),
        (
            Some("\\q\\w{\\e".to_owned()),
            vec![warning('q', 100), warning('e', 106)]
        )
    );
    assert_eq!(
        interpolated("\\{{", false),
        (Some("\\{".to_owned()), vec![])
    );
}

#[test]
fn an_error_is_placed_at_its_piece_after_the_warnings_before_it() {
    let (value, diagnostics) = interpolated("\\q{{\\x4", false);
    assert_eq!(value, Some(String::new()));
    let error = DiagnosticKind::InvalidUnicodeEscape {
        problem: EscapeProblem::Truncated('x'),
        start: 0,
        end: 3,
    };
    assert_eq!(
        diagnostics,
        [
            (
                DiagnosticKind::InvalidEscapeSequence('q'),
                Span::new(100, 102)
            ),
            (error, Span::new(104, 107))
        ]
    );
}

#[test]
fn a_named_escape_ends_its_piece_so_a_later_error_counts_from_after_it() {
    let (value, diagnostics) = interpolated("ab\\N{BULLET}cd\\x4", false);
    assert_eq!(value, Some(String::new()));
    let error = DiagnosticKind::InvalidUnicodeEscape {
        problem: EscapeProblem::Truncated('x'),
        start: 2,
        end: 5,
    };
    assert_eq!(diagnostics, [(error, Span::new(112, 117))]);
}

#[test]
fn an_error_in_a_piece_that_ends_in_a_doubled_brace_is_placed_over_both_braces() {
    let (_, diagnostics) = interpolated("\\x4{{", false);
    let error = DiagnosticKind::InvalidUnicodeEscape {
        problem: EscapeProblem::Truncated('x'),
        start: 0,
        end: 3,
    };
    assert_eq!(diagnostics, [(error, Span::new(100, 105))]);
}
