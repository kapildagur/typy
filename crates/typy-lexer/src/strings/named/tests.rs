use super::super::character_names::{ALIASES, HANGUL_LEADS, HANGUL_TAILS, HANGUL_VOWELS, NAMES};
use super::character_named;

/// Returns each `NAME;HEX` line of a table as a name and a code point.
fn entries(table: &str) -> impl Iterator<Item = (&str, u32)> {
    table.lines().map(|line| {
        let (name, code_point) = line.split_once(';').expect("a NAME;HEX line");
        (
            name,
            u32::from_str_radix(code_point, 16).expect("a hexadecimal code point"),
        )
    })
}

#[test]
fn every_name_and_alias_of_the_table_is_found() {
    for (name, code_point) in entries(NAMES).chain(entries(ALIASES)) {
        assert_eq!(character_named(name), Some(code_point), "{name}");
    }
}

#[test]
fn a_name_is_found_in_either_case() {
    for name in [
        "latin small letter a",
        "Latin Small Letter A",
        "bom",
        "byte order mark",
    ] {
        assert!(character_named(name).is_some(), "{name}");
    }
    assert_eq!(character_named("latin small letter a"), Some(0x61));
    assert_eq!(character_named("bom"), Some(0xFEFF));
}

#[test]
fn a_derived_name_is_the_prefix_and_the_code_point_written_as_cpython_writes_it() {
    for (name, code_point) in [
        ("CJK UNIFIED IDEOGRAPH-4E00", 0x4E00),
        ("cjk unified ideograph-4e00", 0x4E00),
        ("CJK UNIFIED IDEOGRAPH-33479", 0x3_3479),
        ("TANGUT IDEOGRAPH-17000", 0x1_7000),
        ("CJK COMPATIBILITY IDEOGRAPH-F900", 0xF900),
    ] {
        assert_eq!(character_named(name), Some(code_point), "{name}");
    }
    for name in [
        "CJK UNIFIED IDEOGRAPH-04E00",
        "CJK UNIFIED IDEOGRAPH-+4E00",
        "CJK UNIFIED IDEOGRAPH-4E00 ",
        "CJK UNIFIED IDEOGRAPH-",
        "CJK UNIFIED IDEOGRAPH-4DC0",
        "TANGUT IDEOGRAPH-4E00",
    ] {
        assert_eq!(character_named(name), None, "{name}");
    }
}

#[test]
fn every_hangul_syllable_is_found_by_its_jamo() {
    let mut code_point = 0xAC00;
    for lead in HANGUL_LEADS {
        for vowel in HANGUL_VOWELS {
            for tail in HANGUL_TAILS {
                let name = format!("HANGUL SYLLABLE {lead}{vowel}{tail}");
                assert_eq!(character_named(&name), Some(code_point), "{name}");
                code_point += 1;
            }
        }
    }
    assert_eq!(code_point, 0xD7A4);
}

#[test]
fn a_hangul_name_of_no_syllable_is_not_found() {
    for name in [
        "HANGUL SYLLABLE ",
        "HANGUL SYLLABLE X",
        "HANGUL SYLLABLE GAX",
        "HANGUL SYLLABLE GGGA",
    ] {
        assert_eq!(character_named(name), None, "{name}");
    }
}

#[test]
fn what_names_no_character_is_not_found() {
    for name in [
        "",
        "NOT A NAME",
        "LATIN  SMALL LETTER A",
        " LATIN SMALL LETTER A",
        "LATIN SMALL LETTER A ",
        "LATIN CAPITAL LETTER A WITH MACRON AND GRAVE",
        "\u{e9}",
        "ZZZZ",
        "A",
    ] {
        assert_eq!(character_named(name), None, "{name:?}");
    }
}
