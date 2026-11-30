//! Tests of names, keywords and soft keywords.

use super::{
    Keyword, ScannedName, SoftKeyword, invalid_character, is_name_start, is_printable, scan,
    unicode_tables,
};
use crate::diagnostics::DiagnosticKind;
use crate::source::{Cursor, Source};

fn scanned(text: &str) -> (ScannedName, u32) {
    let source = Source::new(text).expect("a source");
    let mut cursor = Cursor::new(&source);
    let name = scan(&mut cursor);
    (name, cursor.position())
}

#[test]
fn every_keyword_is_found_by_its_spelling_and_only_by_it() {
    assert_eq!(Keyword::ALL.len(), 35);
    for keyword in Keyword::ALL {
        assert_eq!(Keyword::from_name(keyword.text()), Some(keyword));
    }
    for name in ["none", "TRUE", "match", "type", "print", ""] {
        assert_eq!(Keyword::from_name(name), None, "{name}");
    }
}

#[test]
fn every_soft_keyword_is_found_by_its_spelling() {
    for keyword in SoftKeyword::ALL {
        assert_eq!(SoftKeyword::from_name(keyword.text()), Some(keyword));
    }
    assert_eq!(SoftKeyword::from_name("lazy"), Some(SoftKeyword::Lazy));
    assert_eq!(SoftKeyword::from_name("_"), Some(SoftKeyword::Underscore));
    assert_eq!(SoftKeyword::from_name("if"), None);
}

#[test]
fn a_name_is_read_up_to_the_first_character_that_cannot_continue_it() {
    let cases = [
        ("name rest", ScannedName::Valid(None), 4),
        ("_private1(", ScannedName::Valid(None), 9),
        ("if x", ScannedName::Valid(Some(Keyword::If)), 2),
        ("None.", ScannedName::Valid(Some(Keyword::None)), 4),
        ("ř_1 =", ScannedName::Valid(None), 4),
        ("蛇", ScannedName::Valid(None), 3),
        ("ﬁⁿₐˡᵢᶻₐᵗᵢᵒₙ", ScannedName::Valid(None), 32),
    ];
    for (text, expected, end) in cases {
        assert_eq!(scanned(text), (expected, end), "{text}");
    }
}

#[test]
fn a_name_stops_before_a_character_cpython_rejects_in_it() {
    let euro = DiagnosticKind::InvalidCharacter('€');
    assert_eq!(
        scanned("a€b"),
        (
            ScannedName::EndedByInvalid {
                has_name: true,
                diagnostic: euro
            },
            1
        )
    );
    assert_eq!(
        scanned("€"),
        (
            ScannedName::EndedByInvalid {
                has_name: false,
                diagnostic: euro
            },
            0
        )
    );
    let space = DiagnosticKind::InvalidNonPrintableCharacter('\u{a0}');
    assert_eq!(
        scanned("a\u{a0}"),
        (
            ScannedName::EndedByInvalid {
                has_name: true,
                diagnostic: space
            },
            1
        )
    );
    // A combining mark may continue a name but not start one.
    let mark = invalid_character('\u{301}');
    assert_eq!(
        scanned("\u{301}"),
        (
            ScannedName::EndedByInvalid {
                has_name: false,
                diagnostic: mark
            },
            0
        )
    );
}

#[test]
fn every_non_ascii_character_may_start_a_name_until_it_is_checked() {
    assert!(is_name_start('a') && is_name_start('Z') && is_name_start('_'));
    assert!(is_name_start('€') && is_name_start('蛇'));
    assert!(!is_name_start('1') && !is_name_start('$') && !is_name_start(' '));
}

#[test]
fn printable_characters_are_those_cpython_prints() {
    assert!(is_printable(' ') && is_printable('~') && is_printable('€') && is_printable('蛇'));
    assert!(
        !is_printable('\t')
            && !is_printable('\u{7f}')
            && !is_printable('\u{a0}')
            && !is_printable('\u{feff}')
    );
}

#[test]
fn the_generated_tables_are_sorted_ranges_without_overlap() {
    for table in [
        unicode_tables::NAME_START,
        unicode_tables::NAME_CONTINUE,
        unicode_tables::PRINTABLE,
    ] {
        assert!(table.iter().all(|&(low, high)| 0x80 <= low && low <= high));
        assert!(table.windows(2).all(|pair| pair[0].1 + 1 < pair[1].0));
    }
}
