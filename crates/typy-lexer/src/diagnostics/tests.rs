//! Tests of diagnostic classes and messages; `tests/diagnostics.rs` checks them against CPython.

use super::{Diagnostic, DiagnosticClass, DiagnosticKind, LiteralForm, Severity};
use crate::interpolation::InterpolatedKind;
use crate::source::Span;

#[test]
fn each_kind_has_cpythons_class() {
    let cases = [
        (DiagnosticKind::InvalidSyntax, DiagnosticClass::SyntaxError),
        (
            DiagnosticKind::LiteralFollowedByKeyword(LiteralForm::Decimal),
            DiagnosticClass::SyntaxWarning,
        ),
        (
            DiagnosticKind::InvalidEscapeBeforeBrace('{'),
            DiagnosticClass::SyntaxWarning,
        ),
        (
            DiagnosticKind::TooManyIndentationLevels,
            DiagnosticClass::IndentationError,
        ),
        (
            DiagnosticKind::InconsistentDedent,
            DiagnosticClass::IndentationError,
        ),
        (DiagnosticKind::InconsistentTabs, DiagnosticClass::TabError),
        (
            DiagnosticKind::UnclosedBracket('('),
            DiagnosticClass::SyntaxError,
        ),
    ];
    for (kind, class) in cases {
        assert_eq!(kind.class(), class, "{kind:?}");
    }
}

#[test]
fn only_a_warning_class_has_warning_severity() {
    assert_eq!(DiagnosticClass::SyntaxWarning.severity(), Severity::Warning);
    for class in [
        DiagnosticClass::SyntaxError,
        DiagnosticClass::IndentationError,
        DiagnosticClass::TabError,
    ] {
        assert_eq!(class.severity(), Severity::Error);
    }
}

#[test]
fn each_class_has_its_python_name() {
    let names = [
        DiagnosticClass::SyntaxError.name(),
        DiagnosticClass::IndentationError.name(),
        DiagnosticClass::TabError.name(),
        DiagnosticClass::SyntaxWarning.name(),
    ];
    assert_eq!(
        names,
        [
            "SyntaxError",
            "IndentationError",
            "TabError",
            "SyntaxWarning"
        ]
    );
}

fn assert_messages(cases: &[(DiagnosticKind, &str)]) {
    for (kind, message) in cases {
        assert_eq!(kind.to_string(), *message, "{kind:?}");
    }
}

#[test]
fn messages_of_characters_and_numbers_are_cpythons() {
    assert_messages(&[
        (
            DiagnosticKind::InvalidCharacter('€'),
            "invalid character '€' (U+20AC)",
        ),
        (
            DiagnosticKind::InvalidNonPrintableCharacter('\u{1}'),
            "invalid non-printable character U+0001",
        ),
        (
            DiagnosticKind::InvalidNonPrintableCharacter('\u{e0001}'),
            "invalid non-printable character U+E0001",
        ),
        (DiagnosticKind::InvalidSyntax, "invalid syntax"),
        (
            DiagnosticKind::InvalidLiteral(LiteralForm::Decimal),
            "invalid decimal literal",
        ),
        (
            DiagnosticKind::InvalidLiteral(LiteralForm::Hexadecimal),
            "invalid hexadecimal literal",
        ),
        (
            DiagnosticKind::InvalidLiteral(LiteralForm::Binary),
            "invalid binary literal",
        ),
        (
            DiagnosticKind::InvalidLiteral(LiteralForm::Imaginary),
            "invalid imaginary literal",
        ),
        (
            DiagnosticKind::LiteralFollowedByKeyword(LiteralForm::Octal),
            "invalid octal literal",
        ),
        (
            DiagnosticKind::InvalidDigit {
                digit: '9',
                form: LiteralForm::Octal,
            },
            "invalid digit '9' in octal literal",
        ),
        (
            DiagnosticKind::LeadingZeros,
            "leading zeros in decimal integer literals are not permitted; use an 0o prefix for octal integers",
        ),
    ]);
}

#[test]
fn messages_of_strings_are_cpythons() {
    assert_messages(&[
        (
            DiagnosticKind::IncompatiblePrefixes('u', 'r'),
            "'u' and 'r' prefixes are incompatible",
        ),
        (
            DiagnosticKind::UnterminatedString {
                detected_at_line: 4,
                escaped_quote: false,
            },
            "unterminated string literal (detected at line 4)",
        ),
        (
            DiagnosticKind::UnterminatedString {
                detected_at_line: 1,
                escaped_quote: true,
            },
            "unterminated string literal (detected at line 1); perhaps you escaped the end quote?",
        ),
        (
            DiagnosticKind::UnterminatedTripleQuotedString {
                detected_at_line: 9,
            },
            "unterminated triple-quoted string literal (detected at line 9)",
        ),
    ]);
}

#[test]
fn messages_of_f_strings_and_t_strings_are_cpythons() {
    let f_string = InterpolatedKind::FString;
    let t_string = InterpolatedKind::TString;
    assert_messages(&[
        (
            DiagnosticKind::UnterminatedInterpolatedString {
                kind: f_string,
                triple_quoted: false,
                detected_at_line: 3,
            },
            "unterminated f-string literal (detected at line 3)",
        ),
        (
            DiagnosticKind::UnterminatedInterpolatedString {
                kind: t_string,
                triple_quoted: true,
                detected_at_line: 2,
            },
            "unterminated triple-quoted t-string literal (detected at line 2)",
        ),
        (
            DiagnosticKind::ExpectingClosingBrace {
                kind: f_string,
                opening_line: None,
            },
            "f-string: expecting '}'",
        ),
        (
            DiagnosticKind::ExpectingClosingBrace {
                kind: f_string,
                opening_line: Some(3),
            },
            "f-string: expecting '}' to close '{' on line 3",
        ),
        (
            DiagnosticKind::SingleClosingBrace(t_string),
            "t-string: single '}' is not allowed",
        ),
        (
            DiagnosticKind::UnmatchedInInterpolation {
                kind: t_string,
                bracket: ']',
            },
            "t-string: unmatched ']'",
        ),
        (
            DiagnosticKind::ExpressionsNestedTooDeeply(f_string),
            "f-string: expressions nested too deeply",
        ),
        (
            DiagnosticKind::NewlineInFormatSpecifier(f_string),
            "f-string: newlines are not allowed in format specifiers for single quoted f-strings",
        ),
        (
            DiagnosticKind::TooManyNestedInterpolatedStrings,
            "too many nested f-strings or t-strings",
        ),
        (
            DiagnosticKind::InvalidEscapeBeforeBrace('}'),
            "\"\\}\" is an invalid escape sequence. Such sequences will not work in the future. \
             Did you mean \"\\\\}\"? A raw string is also an option.",
        ),
    ]);
}

#[test]
fn messages_of_line_structure_are_cpythons() {
    assert_messages(&[
        (
            DiagnosticKind::UnexpectedCharacterAfterLineContinuation,
            "unexpected character after line continuation character",
        ),
        (
            DiagnosticKind::UnexpectedEndOfFile,
            "unexpected EOF while parsing",
        ),
        (DiagnosticKind::UnclosedBracket('['), "'[' was never closed"),
        (DiagnosticKind::UnmatchedBracket(')'), "unmatched ')'"),
        (
            DiagnosticKind::MismatchedBracket {
                closing: ')',
                opening: '[',
                opening_line: None,
            },
            "closing parenthesis ')' does not match opening parenthesis '['",
        ),
        (
            DiagnosticKind::MismatchedBracket {
                closing: '}',
                opening: '(',
                opening_line: Some(2),
            },
            "closing parenthesis '}' does not match opening parenthesis '(' on line 2",
        ),
        (
            DiagnosticKind::TooManyNestedBrackets,
            "too many nested parentheses",
        ),
        (
            DiagnosticKind::TooManyIndentationLevels,
            "too many levels of indentation",
        ),
        (
            DiagnosticKind::InconsistentDedent,
            "unindent does not match any outer indentation level",
        ),
        (
            DiagnosticKind::InconsistentTabs,
            "inconsistent use of tabs and spaces in indentation",
        ),
    ]);
}

#[test]
fn a_diagnostic_reports_its_kind_span_severity_and_message() {
    let diagnostic = Diagnostic::new(DiagnosticKind::UnmatchedBracket(')'), Span::new(3, 4));
    assert_eq!(diagnostic.kind(), DiagnosticKind::UnmatchedBracket(')'));
    assert_eq!(diagnostic.span(), Span::new(3, 4));
    assert_eq!(diagnostic.severity(), Severity::Error);
    assert_eq!(diagnostic.message(), "unmatched ')'");
}
