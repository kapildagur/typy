use super::{Warning, decode_bytes, decode_text, normalized, raw_text};
use crate::diagnostics::{DiagnosticKind, EscapeProblem};

fn code_points(text: &str) -> Vec<u32> {
    let decoding = decode_text(text);
    assert_eq!(decoding.error, None, "{text:?}");
    decoding.value.code_points().collect()
}

fn chars(text: &str) -> Vec<u32> {
    text.chars().map(u32::from).collect()
}

#[test]
fn each_simple_escape_gives_its_character() {
    let text = "\\\\\\'\\\"\\a\\b\\f\\n\\r\\t\\v";
    assert_eq!(code_points(text), chars("\\'\"\x07\x08\x0c\n\r\t\x0b"));
    assert_eq!(decode_bytes(text).value, b"\\'\"\x07\x08\x0c\n\r\t\x0b");
}

#[test]
fn a_backslash_before_a_newline_joins_the_lines() {
    for text in ["a\\\nb", "a\\\r\nb", "a\\\rb"] {
        assert_eq!(code_points(text), chars("ab"), "{text:?}");
        assert_eq!(decode_bytes(text).value, b"ab", "{text:?}");
    }
}

#[test]
fn newlines_are_read_as_line_feeds() {
    assert_eq!(code_points("a\r\nb\rc\r\r\nd"), chars("a\nb\nc\n\nd"));
    assert_eq!(raw_text("a\r\nb").as_str(), Some("a\nb"));
    assert_eq!(normalized("\r\n").len(), 1);
}

#[test]
fn octal_escapes_read_up_to_three_digits() {
    assert_eq!(code_points("\\0\\08\\1234\\7"), chars("\0\08S4\x07"));
    let decoding = decode_text("x\\777\\q");
    assert_eq!(
        decoding.value.code_points().collect::<Vec<_>>(),
        [0x78, 0o777, 0x5C, 0x71]
    );
    let warning = Warning {
        kind: DiagnosticKind::InvalidOctalEscape(0o777),
        start: 1,
        end: 5,
    };
    assert_eq!(decoding.warning, Some(warning));
    assert_eq!(decode_bytes("\\101\\0").value, b"A\0");
    let bytes = decode_bytes("\\777\\400");
    assert_eq!(bytes.value, [0xFF, 0x00]);
    assert_eq!(
        bytes.warning.map(|warning| warning.kind),
        Some(warning.kind)
    );
}

#[test]
fn hexadecimal_escapes_give_any_code_point_surrogates_included() {
    assert_eq!(
        code_points("\\x41\\u20ac\\U0001F600"),
        chars("A\u{20ac}\u{1f600}")
    );
    assert_eq!(code_points("\\ud83d\\ude00"), [0xD83D, 0xDE00]);
    assert_eq!(decode_bytes("\\x41\\xfF").value, [0x41, 0xFF]);
}

#[test]
fn a_named_escape_gives_its_character_in_either_case() {
    assert_eq!(
        code_points("\\N{BOM}\\N{latin small letter a}"),
        [0xFEFF, 0x61]
    );
}

#[test]
fn only_the_first_invalid_escape_warns() {
    let decoding = decode_text("\\q\\w");
    assert_eq!(decoding.value.as_str(), Some("\\q\\w"));
    let expected = Warning {
        kind: DiagnosticKind::InvalidEscapeSequence('q'),
        start: 0,
        end: 2,
    };
    assert_eq!(decoding.warning, Some(expected));
    let bytes = decode_bytes("\\N{BOM}\\u");
    assert_eq!(bytes.value, b"\\N{BOM}\\u");
    assert_eq!(
        bytes.warning.map(|warning| warning.kind),
        Some(DiagnosticKind::InvalidEscapeSequence('N'))
    );
}

#[test]
fn a_backslash_before_a_non_ascii_character_or_the_end_stays() {
    for (text, expected) in [
        ("\\\u{e9}", "\\\u{e9}"),
        ("\\\\\u{e9}", "\\\u{e9}"),
        ("a\\", "a\\"),
    ] {
        let decoding = decode_text(text);
        assert_eq!(decoding.value.as_str(), Some(expected), "{text:?}");
        assert_eq!(decoding.warning, None, "{text:?}");
    }
    assert_eq!(decode_bytes("a\\").value, b"a\\");
}

#[test]
fn codec_errors_count_the_bytes_of_cpythons_view() {
    use EscapeProblem::{IllegalCharacter, MalformedName, Truncated, UnknownName};
    for (text, problem, start, end) in [
        ("\\x4", Truncated('x'), 0, 3),
        ("\\xg", Truncated('x'), 0, 2),
        ("\u{e9}\\x4", Truncated('x'), 10, 13),
        ("\u{e9}\u{e9}\\x4", Truncated('x'), 20, 23),
        ("\\u12", Truncated('u'), 0, 4),
        ("\\U0011", Truncated('U'), 0, 6),
        ("\\U00110000", IllegalCharacter, 0, 10),
        ("\\N", MalformedName, 0, 2),
        ("\\N\u{e9}", MalformedName, 0, 2),
        ("\\N{", MalformedName, 0, 3),
        ("\\N{}", MalformedName, 0, 3),
        ("\\N{BOM", MalformedName, 0, 6),
        ("\u{e9}\\N{BOM", MalformedName, 10, 16),
        ("\\N{BO\\\u{e9}", MalformedName, 0, 21),
        ("\\N{NOT A NAME}", UnknownName, 0, 14),
        ("\\N{\u{e9}}", UnknownName, 0, 14),
        ("\\N{ab\\\u{e9}}", UnknownName, 0, 22),
        ("\\N{a\\}", UnknownName, 0, 6),
        (
            "\\N{LATIN SMALL LETTER A}\u{e9}\\x4",
            Truncated('x'),
            34,
            37,
        ),
    ] {
        let decoding = decode_text(text);
        let expected = DiagnosticKind::InvalidUnicodeEscape {
            problem,
            start,
            end,
        };
        assert_eq!(decoding.error, Some(expected), "{text:?}");
        assert!(decoding.value.is_empty(), "{text:?}");
    }
}

#[test]
fn a_bytes_hex_escape_without_two_digits_is_refused_at_its_backslash() {
    for (text, position) in [("ab\\x4", 2), ("ab\\x4g", 2), ("a\r\nb\\x", 3)] {
        let decoding = decode_bytes(text);
        assert_eq!(
            decoding.error,
            Some(DiagnosticKind::InvalidBytesHexEscape { position }),
            "{text:?}"
        );
        assert_eq!(decoding.value, b"");
    }
}
