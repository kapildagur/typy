//! Tests of string prefixes, quotes and where a literal ends.

use super::{Quotes, StringEnd, StringPrefix, scan_body};
use crate::diagnostics::DiagnosticKind;
use crate::source::{Cursor, Source};

#[test]
fn a_prefix_is_letters_from_brfut_each_once_before_a_quote() {
    let cases = [
        ("r'x'", Some(("r", 1))),
        ("Rb\"x\"", Some(("br", 2))),
        ("bR'x'", Some(("br", 2))),
        ("f'x'", Some(("f", 1))),
        ("rF'x'", Some(("rf", 2))),
        ("t'x'", Some(("t", 1))),
        ("Tr'x'", Some(("rt", 2))),
        ("u'x'", Some(("u", 1))),
        ("ub'x'", Some(("bu", 2))),
        ("burft'x'", Some(("brfut", 5))),
        ("bb'x'", None),
        ("rbx'x'", None),
        ("abc'x'", None),
        ("r", None),
        ("'x'", None),
        ("\"x\"", None),
    ];
    for (text, expected) in cases {
        let found =
            StringPrefix::before_quote(text).map(|(prefix, length)| (letters(prefix), length));
        let expected = expected.map(|(letters, length)| (letters.to_owned(), length));
        assert_eq!(found, expected, "{text}");
    }
}

fn letters(prefix: StringPrefix) -> String {
    [
        (prefix.is_bytes(), 'b'),
        (prefix.is_raw(), 'r'),
        (prefix.is_formatted(), 'f'),
        (prefix.is_unicode(), 'u'),
        (prefix.is_template(), 't'),
    ]
    .iter()
    .filter(|(present, _)| *present)
    .map(|&(_, letter)| letter)
    .collect()
}

#[test]
fn incompatible_letters_are_reported_in_cpythons_order() {
    let pair = |text: &str| {
        StringPrefix::before_quote(text).and_then(|(prefix, _)| prefix.incompatible_letters())
    };
    assert_eq!(pair("ub''"), Some(('u', 'b')));
    assert_eq!(pair("ur''"), Some(('u', 'r')));
    assert_eq!(pair("uf''"), Some(('u', 'f')));
    assert_eq!(pair("ut''"), Some(('u', 't')));
    assert_eq!(pair("bf''"), Some(('b', 'f')));
    assert_eq!(pair("bt''"), Some(('b', 't')));
    assert_eq!(pair("ft''"), Some(('f', 't')));
    assert_eq!(pair("burft''"), Some(('u', 'b')));
    for valid in ["rb''", "rf''", "rt''", "u''", "f''"] {
        assert_eq!(pair(valid), None, "{valid}");
    }
}

#[test]
fn a_prefix_shows_its_letters_when_debugged() {
    let (prefix, _) = StringPrefix::before_quote("Rb''").expect("a prefix");
    assert_eq!(format!("{prefix:?}"), "StringPrefix(\"br\")");
}

fn opened(text: &str) -> (Quotes, u32) {
    let source = Source::new(text).expect("a source");
    let mut cursor = Cursor::new(&source);
    let quotes = Quotes::scan_opening(&mut cursor);
    (quotes, cursor.position())
}

#[test]
fn opening_quotes_are_single_or_triple() {
    assert_eq!(opened("'x'"), (Quotes::Single, 1));
    assert_eq!(opened("\"x\""), (Quotes::Double, 1));
    assert_eq!(opened("'''x'''"), (Quotes::TripleSingle, 3));
    assert_eq!(opened("\"\"\"x\"\"\""), (Quotes::TripleDouble, 3));
    // Two quotes are an empty string: only the opening one is read.
    assert_eq!(opened("''"), (Quotes::Single, 1));
}

#[test]
fn quotes_report_their_character_text_and_tripleness() {
    assert_eq!(
        (
            Quotes::TripleSingle.character(),
            Quotes::TripleSingle.text()
        ),
        ('\'', "'''")
    );
    assert_eq!(
        (Quotes::Double.character(), Quotes::Double.is_triple()),
        ('"', false)
    );
    assert!(Quotes::TripleDouble.is_triple());
}

fn body(text: &str) -> (StringEnd, &str) {
    let source = Source::new(text).expect("a source");
    let mut cursor = Cursor::new(&source);
    let quotes = Quotes::scan_opening(&mut cursor);
    let end = scan_body(&mut cursor, quotes);
    (end, cursor.text_from(0))
}

#[test]
fn a_literal_ends_at_its_own_closing_quotes() {
    let cases = [
        ("'abc' rest", "'abc'"),
        ("'' rest", "''"),
        ("'a\"b'", "'a\"b'"),
        ("'a\\'b'", "'a\\'b'"),
        ("'a\\\\' rest", "'a\\\\'"),
        ("'a\\\nb'", "'a\\\nb'"),
        ("'a\\\r\nb'", "'a\\\r\nb'"),
        ("'''a\n'b''c'''", "'''a\n'b''c'''"),
        ("\"\"\"a\"\"\"\" rest", "\"\"\"a\"\"\""),
        ("'''a\r\nb'''", "'''a\r\nb'''"),
    ];
    for (text, literal) in cases {
        assert_eq!(body(text), (StringEnd::Closed, literal), "{text:?}");
    }
}

#[test]
fn an_unterminated_literal_ends_before_its_newline_or_at_the_end() {
    let unterminated = |line, escaped_quote| {
        StringEnd::Unterminated(DiagnosticKind::UnterminatedString {
            detected_at_line: line,
            escaped_quote,
        })
    };
    assert_eq!(body("'abc\nx'"), (unterminated(1, false), "'abc"));
    assert_eq!(body("'abc\r\nx'"), (unterminated(1, false), "'abc"));
    assert_eq!(body("'abc"), (unterminated(1, false), "'abc"));
    assert_eq!(body("'a\\'"), (unterminated(1, true), "'a\\'"));
    assert_eq!(body("'a\\\nb\n"), (unterminated(2, false), "'a\\\nb"));
    let triple = StringEnd::Unterminated(DiagnosticKind::UnterminatedTripleQuotedString {
        detected_at_line: 3,
    });
    assert_eq!(body("'''a\nb\nc\n"), (triple, "'''a\nb\nc\n"));
}
