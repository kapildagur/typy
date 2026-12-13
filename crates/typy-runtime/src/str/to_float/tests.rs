mod cpython;

use super::super::{Str, typy_str_release};
use super::typy_str_to_float;
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::tests::serial;

const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01B3;
const TEXTS: usize = 65536;

/// The pieces a text of the grammar group is made of, as the generator lists them.
const PIECES: [&str; 26] = [
    "0", "1", "5", "9", ".", "e", "E", "+", "-", "_", " ", "\t", "i", "n", "f", "a", "t", "y", "I",
    "N", "F", "A", "\u{661}", "\u{3000}", "\u{e9}", "\0",
];

/// Returns the `str` of `text`.
fn of(text: &str) -> Str {
    Str::of(text.as_bytes(), text.chars().count(), text.is_ascii())
}

/// Returns `float(text)`, or `None` when it raised, the exception forgotten.
fn float(text: &str) -> Option<f64> {
    let value = of(text);
    let mut result = 0.0;
    let raised = typy_str_to_float(value, &mut result);
    typy_str_release(value);
    if raised {
        reported();
        return None;
    }
    Some(result)
}

/// Returns the next state of splitmix64 and the word it gives.
fn splitmix(state: u64) -> (u64, u64) {
    let state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut word = state;
    word = (word ^ (word >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (state, word ^ (word >> 31))
}

/// Returns an index below `count` of `word`, as the generator takes one.
fn index(word: u64, count: usize) -> usize {
    usize::try_from(word % count as u64).expect("below the count")
}

/// Returns the texts of up to ten pieces each, as the generator makes them.
fn grammar_texts() -> Vec<String> {
    let mut state = 1;
    (0..TEXTS)
        .map(|_| {
            let (next, word) = splitmix(state);
            state = next;
            (0..=word % 10)
                .map(|_| {
                    let (next, word) = splitmix(state);
                    state = next;
                    PIECES[index(word, PIECES.len())]
                })
                .collect()
        })
        .collect()
}

/// Returns the decimals of up to 25 digits with a point and an exponent, as the
/// generator makes them.
fn decimal_texts() -> Vec<String> {
    let mut state = 2;
    (0..TEXTS)
        .map(|_| {
            let (next, word) = splitmix(state);
            let count = 1 + index(word, 25);
            let (next, word) = splitmix(next);
            state = next;
            let digits: String = (0..count)
                .map(|place| {
                    char::from(b'0' + u8::try_from((word >> (2 * place)) % 10).expect("a digit"))
                })
                .collect();
            let point = index(word, count + 1);
            let exponent = i64::try_from((word >> 54) % 701).expect("below 701") - 350;
            format!("{}.{}e{exponent}", &digits[..point], &digits[point..])
        })
        .collect()
}

/// Returns the FNV-1a hash of the bits of `float()` of each text, or of `V` for one it
/// raises for, as the generator hashes CPython's.
fn checksum(texts: &[String]) -> u64 {
    let mut hashed = FNV_OFFSET;
    for text in texts {
        let bytes = float(text).map_or(b"V".to_vec(), |value| {
            value.to_bits().to_le_bytes().to_vec()
        });
        for byte in bytes {
            hashed = (hashed ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
        }
    }
    hashed
}

#[test]
fn texts_of_the_characters_the_grammar_turns_on_read_as_cpython_reads_them() {
    let _state = serial();
    assert_eq!(checksum(&grammar_texts()), cpython::GROUPS[0]);
}

#[test]
fn decimals_of_long_digits_and_exponents_round_as_cpython_rounds_them() {
    let _state = serial();
    assert_eq!(checksum(&decimal_texts()), cpython::GROUPS[1]);
}

#[test]
fn a_midpoint_between_two_doubles_rounds_to_the_even_one() {
    let _state = serial();
    for &(text, bits) in &cpython::MIDPOINTS {
        assert_eq!(float(text).map(f64::to_bits), Some(bits), "{text}");
    }
}

#[test]
fn signs_infinities_nans_unicode_digits_and_white_space_read_as_in_cpython() {
    let _state = serial();
    let cases = [
        ("1.5", 1.5),
        (" 1.5 ", 1.5),
        ("\u{a0}1e3\u{2003}", 1000.0),
        ("\u{661}.\u{665}", 1.5),
        ("1_000.5", 1000.5),
        ("\t\n\x0b\x0c\r5\r", 5.0),
        ("\u{85}5", 5.0),
        ("-Infinity", f64::NEG_INFINITY),
        ("iNf", f64::INFINITY),
        (".5", 0.5),
        ("5.", 5.0),
        ("1.e5", 100_000.0),
        ("-1e-400", -0.0),
        ("1e400", f64::INFINITY),
    ];
    for (text, expected) in cases {
        assert_eq!(
            float(text).map(f64::to_bits),
            Some(expected.to_bits()),
            "{text:?}"
        );
    }
    assert_eq!(float("+nan").map(f64::to_bits), Some(f64::NAN.to_bits()));
    assert_eq!(float("-nan").map(f64::to_bits), Some((-f64::NAN).to_bits()));
}

#[test]
fn a_text_cpython_does_not_read_raises_value_error_quoting_its_repr() {
    let _state = serial();
    for (text, quoted) in [
        ("", "''"),
        (" ", "' '"),
        ("1__0", "'1__0'"),
        ("_1", "'_1'"),
        ("1_", "'1_'"),
        ("1_e5", "'1_e5'"),
        ("\u{e9}", "'\u{e9}'"),
        ("\u{661}x", "'\u{661}x'"),
        ("1\0", "'1\\x00'"),
        ("\x1c5", "'\\x1c5'"),
        ("\u{ff11}\u{ff0e}\u{ff15}", "'\u{ff11}\u{ff0e}\u{ff15}'"),
        ("0x10", "'0x10'"),
    ] {
        let value = of(text);
        let mut result = 0.0;
        assert!(typy_str_to_float(value, &mut result), "{text:?}");
        typy_str_release(value);
        assert_eq!(
            reported(),
            format!("ValueError: could not convert string to float: {quoted}\n"),
            "{text:?}"
        );
    }
}

#[test]
fn a_long_text_is_read_in_an_allocation_freed_after_and_quoted_whole() {
    let _state = serial();
    let before = live();
    let digits = format!("1{}", "0".repeat(300));
    assert_eq!(float(&digits), Some(1e300));
    assert_eq!(live(), before);
    let long = "x".repeat(5000);
    let value = of(&long);
    let mut result = 0.0;
    assert!(typy_str_to_float(value, &mut result));
    typy_str_release(value);
    assert_eq!(
        reported(),
        format!("ValueError: could not convert string to float: '{long}'\n")
    );
    assert_eq!(live(), before);
}
