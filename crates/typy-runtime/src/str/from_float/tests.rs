mod cpython;

use super::typy_str_from_float;
use crate::alloc::live;
use crate::str::typy_str_release;
use crate::tests::serial;

/// The FNV-1a hash's start and prime, 64 bits.
const FNV: (u64, u64) = (0xCBF2_9CE4_8422_2325, 0x100_0000_01B3);

/// Returns the text of `value`.
fn text(value: f64) -> String {
    let written = typy_str_from_float(value);
    let text = String::from_utf8(written.bytes().to_vec()).expect("ASCII");
    typy_str_release(written);
    text
}

/// Returns the next state of splitmix64 after `state`, and the word it gives.
fn splitmix(state: u64) -> (u64, u64) {
    let state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut word = state;
    word = (word ^ (word >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (state, word ^ (word >> 31))
}

/// Returns the groups of doubles the generator gives CPython's checksums of, in order.
fn groups() -> Vec<Vec<f64>> {
    let mut found = Vec::new();
    let mut state = 0;
    for _ in 0..16 {
        let mut group = Vec::new();
        for _ in 0..16_384 {
            let word;
            (state, word) = splitmix(state);
            group.push(f64::from_bits(word));
        }
        found.push(group);
    }
    let mut ends = Vec::new();
    for exponent in 0..2047_u64 {
        for mantissa in [0, 1, 1 << 51, (1 << 52) - 1] {
            let bits = (exponent << 52) | mantissa;
            ends.extend([f64::from_bits(bits), f64::from_bits(bits | 1 << 63)]);
        }
    }
    found.push(ends);
    let mut ties = Vec::new();
    for _ in 0..1024 {
        let word;
        (state, word) = splitmix(state);
        let whole = 10_u64.pow(14) + word % ((1 << 50) - 10_u64.pow(14));
        #[allow(
            clippy::cast_precision_loss,
            reason = "a whole number below 2^50 is exact as a double"
        )]
        let whole = whole as f64;
        ties.extend([0.125, 0.375, 0.625, 0.875].map(|fraction| whole + fraction));
    }
    found.push(ties);
    let tens = (-323..309)
        .map(|exponent| format!("1e{exponent}").parse().expect("a power of ten"))
        .collect();
    found.push(tens);
    found
}

#[test]
fn a_float_is_written_as_cpython_writes_it() {
    let _state = serial();
    let before = live();
    let cases = [
        (0.0, "0.0"),
        (-0.0, "-0.0"),
        (1.0, "1.0"),
        (1.5, "1.5"),
        (100.0, "100.0"),
        (1e15, "1000000000000000.0"),
        (1e16, "1e+16"),
        (1.5e16, "1.5e+16"),
        (123_456_789_012_345_678.0, "1.2345678901234568e+17"),
        (0.0001, "0.0001"),
        (0.000_01, "1e-05"),
        (1.5e-5, "1.5e-05"),
        (1e-300, "1e-300"),
        (5e-324, "5e-324"),
        (1.797_693_134_862_315_7e308, "1.7976931348623157e+308"),
        (1e100, "1e+100"),
        (-1e-7, "-1e-07"),
        (12_345.678, "12345.678"),
        (0.1, "0.1"),
        (f64::INFINITY, "inf"),
        (f64::NEG_INFINITY, "-inf"),
        (f64::NAN, "nan"),
        (-f64::NAN, "nan"),
    ];
    for (value, expected) in cases {
        assert_eq!(text(value), expected, "{value:e}");
    }
    assert_eq!(live(), before);
}

#[test]
fn the_text_of_each_group_of_doubles_is_cpythons() {
    let _state = serial();
    for (index, (group, &expected)) in groups().iter().zip(&cpython::GROUPS).enumerate() {
        let mut checksum = FNV.0;
        for &value in group {
            for &byte in text(value).as_bytes().iter().chain(&[0]) {
                checksum = (checksum ^ u64::from(byte)).wrapping_mul(FNV.1);
            }
        }
        assert_eq!(checksum, expected, "group {index}");
    }
}
