//! Tests of numeric literals; `tests/diagnostics.rs` holds their messages as CPython gives them.

use super::{NumberKind, scan};
use crate::diagnostics::{Diagnostic, DiagnosticKind, LiteralForm};
use crate::source::{Cursor, Source};

fn scanned(text: &str) -> (NumberKind, &str, Vec<DiagnosticKind>) {
    let source = Source::new(text).expect("a source");
    let mut cursor = Cursor::new(&source);
    let mut diagnostics = Vec::new();
    let kind = scan(&mut cursor, &mut diagnostics);
    let kinds = diagnostics.iter().map(Diagnostic::kind).collect();
    (kind, cursor.text_from(0), kinds)
}

#[test]
fn valid_literals_are_read_whole() {
    let cases = [
        ("0", NumberKind::Integer),
        ("00", NumberKind::Integer),
        ("0_0", NumberKind::Integer),
        ("1_000_000", NumberKind::Integer),
        ("0x_1f", NumberKind::Integer),
        ("0XDEAD_BEEF", NumberKind::Integer),
        ("0o17", NumberKind::Integer),
        ("0b1_0", NumberKind::Integer),
        ("1.", NumberKind::Float),
        (".5", NumberKind::Float),
        ("3.14_15", NumberKind::Float),
        ("1e10", NumberKind::Float),
        ("1E+5", NumberKind::Float),
        ("2.5e-3", NumberKind::Float),
        ("1.e5", NumberKind::Float),
        ("0e0", NumberKind::Float),
        ("09.5", NumberKind::Float),
        ("1j", NumberKind::Imaginary),
        ("1.5J", NumberKind::Imaginary),
        ("09j", NumberKind::Imaginary),
        ("1e3j", NumberKind::Imaginary),
    ];
    for (text, kind) in cases {
        assert_eq!(scanned(text), (kind, text, vec![]), "{text}");
    }
}

#[test]
fn a_literal_ends_before_what_cannot_continue_it() {
    let cases = [
        ("1 .real", "1"),
        ("1..real", "1."),
        ("1)", "1"),
        ("0x1f+", "0x1f"),
        ("1é", "1"),
    ];
    for (text, literal) in cases {
        let (_, read, diagnostics) = scanned(text);
        assert_eq!((read, diagnostics), (literal, vec![]), "{text}");
    }
}

#[test]
fn a_keyword_right_after_a_literal_warns_and_starts_the_next_token() {
    let warning = |form| vec![DiagnosticKind::LiteralFollowedByKeyword(form)];
    let cases = [
        ("1if", "1", warning(LiteralForm::Decimal)),
        ("1in", "1", warning(LiteralForm::Decimal)),
        ("1is", "1", warning(LiteralForm::Decimal)),
        ("1and", "1", warning(LiteralForm::Decimal)),
        ("1else", "1", warning(LiteralForm::Decimal)),
        ("1.0for", "1.0", warning(LiteralForm::Decimal)),
        ("1or", "1", warning(LiteralForm::Decimal)),
        ("1not", "1", warning(LiteralForm::Decimal)),
        ("0b1if", "0b1", warning(LiteralForm::Binary)),
        ("0o7or", "0o7", warning(LiteralForm::Octal)),
        ("1jif", "1j", warning(LiteralForm::Imaginary)),
    ];
    for (text, literal, diagnostics) in cases {
        let (_, read, found) = scanned(text);
        assert_eq!((read, found), (literal, diagnostics), "{text}");
    }
}

#[test]
fn a_malformed_literal_is_one_token_with_one_error() {
    let invalid = |form| vec![DiagnosticKind::InvalidLiteral(form)];
    let cases = [
        ("1abc", "1abc", invalid(LiteralForm::Decimal)),
        ("1andy", "1andy", invalid(LiteralForm::Decimal)),
        ("1and_", "1and_", invalid(LiteralForm::Decimal)),
        ("1andé", "1and", invalid(LiteralForm::Decimal)),
        ("1e", "1e", invalid(LiteralForm::Decimal)),
        ("1e+", "1e+", invalid(LiteralForm::Decimal)),
        ("1__0", "1__0", invalid(LiteralForm::Decimal)),
        ("1_", "1_", invalid(LiteralForm::Decimal)),
        ("0_", "0_", invalid(LiteralForm::Decimal)),
        ("1.0_", "1.0_", invalid(LiteralForm::Decimal)),
        ("0x", "0x", invalid(LiteralForm::Hexadecimal)),
        ("0xg", "0xg", invalid(LiteralForm::Hexadecimal)),
        ("0x1_", "0x1_", invalid(LiteralForm::Hexadecimal)),
        ("0o", "0o", invalid(LiteralForm::Octal)),
        ("0b", "0b", invalid(LiteralForm::Binary)),
        ("1jx", "1jx", invalid(LiteralForm::Imaginary)),
        ("1j2", "1j2", invalid(LiteralForm::Imaginary)),
        ("012", "012", vec![DiagnosticKind::LeadingZeros]),
        ("0_7", "0_7", vec![DiagnosticKind::LeadingZeros]),
        (
            "0o8",
            "0o8",
            vec![DiagnosticKind::InvalidDigit {
                digit: '8',
                form: LiteralForm::Octal,
            }],
        ),
        (
            "0o18",
            "0o18",
            vec![DiagnosticKind::InvalidDigit {
                digit: '8',
                form: LiteralForm::Octal,
            }],
        ),
        (
            "0b12",
            "0b12",
            vec![DiagnosticKind::InvalidDigit {
                digit: '2',
                form: LiteralForm::Binary,
            }],
        ),
    ];
    for (text, literal, diagnostics) in cases {
        let (_, read, found) = scanned(text);
        assert_eq!((read, found), (literal, diagnostics), "{text}");
    }
}

#[test]
fn leading_zeros_before_a_fraction_or_an_imaginary_unit_are_allowed() {
    assert_eq!(scanned("012.5"), (NumberKind::Float, "012.5", vec![]));
    assert_eq!(scanned("012e1"), (NumberKind::Float, "012e1", vec![]));
    assert_eq!(scanned("012j"), (NumberKind::Imaginary, "012j", vec![]));
}
