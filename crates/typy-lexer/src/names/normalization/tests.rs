use std::borrow::Cow;

use super::normalize_name;

#[test]
fn an_ascii_name_is_borrowed_as_it_is() {
    assert!(matches!(
        normalize_name("snake_case"),
        Cow::Borrowed("snake_case")
    ));
}

#[test]
fn compatibility_characters_become_their_plain_form() {
    for (name, expected) in [
        ("\u{fb01}le", "file"),
        ("\u{ff49}\u{ff46}", "if"),
        ("x\u{2126}", "x\u{3a9}"),
        ("\u{212b}", "\u{c5}"),
        ("\u{2075}", "5"),
    ] {
        assert_eq!(normalize_name(name), expected, "{name:?}");
    }
}

#[test]
fn a_base_and_its_marks_compose_in_canonical_order() {
    for (name, expected) in [
        ("e\u{301}", "\u{e9}"),
        ("A\u{30a}", "\u{c5}"),
        ("a\u{302}\u{323}", "\u{1ead}"),
        ("a\u{323}\u{302}", "\u{1ead}"),
        ("\u{301}a", "\u{301}a"),
        ("a\u{301}\u{301}", "\u{e1}\u{301}"),
        ("a\u{31b}\u{301}", "\u{e1}\u{31b}"),
        ("a\u{305}\u{301}", "a\u{305}\u{301}"),
    ] {
        assert_eq!(normalize_name(name), expected, "{name:?}");
    }
}

#[test]
fn hangul_jamo_compose_into_syllables_and_syllables_stay() {
    for (name, expected) in [
        ("\u{1100}\u{1161}", "\u{ac00}"),
        ("\u{1100}\u{1161}\u{11a8}", "\u{ac01}"),
        ("\u{ac00}\u{11a8}", "\u{ac01}"),
        ("\u{d55c}", "\u{d55c}"),
        ("\u{ac01}\u{11a8}", "\u{ac01}\u{11a8}"),
        ("\u{1100}\u{1100}", "\u{1100}\u{1100}"),
    ] {
        assert_eq!(normalize_name(name), expected, "{name:?}");
    }
}

#[test]
fn an_excluded_composition_stays_decomposed() {
    assert_eq!(normalize_name("\u{958}"), "\u{915}\u{93c}");
}
