mod cpython;

use super::arm::pow;
use super::variant::{Arithmetic, Fused, Plain, fused};
use super::{Refusal, chosen, typy_float_pow};
use crate::exception::tests::reported;
use crate::tests::serial;

const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01B3;
const GROUP_SIZE: usize = 16384;

/// Values whose powers with each other are the edges of `float.__pow__`, as the
/// generator lists them.
const SPECIALS: [f64; 21] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    -0.5,
    2.0,
    -2.0,
    3.0,
    -3.0,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    5e-324,
    -5e-324,
    f64::MAX,
    f64::MIN,
    1e-300,
    1e300,
    1.000_000_000_000_000_2,
    0.999_999_999_999_999_9,
];

/// A signaling NaN, which glibc's `pow` quiets where its result is the NaN itself.
const SIGNALING: f64 = f64::from_bits(0x7FF4_0000_0000_0000);

/// Values at the edges of each branch of C's `pow`, as the generator lists them: zeros,
/// ones, infinities, NaNs, the subnormals, exponents below 2^-65 and from 2^63 on, and
/// whole and odd numbers.
const EDGES: [f64; 30] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    -0.5,
    2.0,
    -2.0,
    3.0,
    -3.0,
    2.5,
    -2.5,
    f64::INFINITY,
    f64::NEG_INFINITY,
    f64::NAN,
    SIGNALING,
    5e-324,
    -5e-324,
    2.2e-308,
    -2.2e-308,
    f64::MAX,
    f64::MIN,
    1e-20,
    -1e-20,
    1e19,
    -1e19,
    9_007_199_254_740_993.0,
    1.000_000_000_000_000_2,
    0.999_999_999_999_999_9,
    -0.999_999_999_999_999_9,
];

/// Returns the next state of splitmix64 and the word it gives.
fn splitmix(state: u64) -> (u64, u64) {
    let state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut word = state;
    word = (word ^ (word >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (state, word ^ (word >> 31))
}

/// Returns a double from 0 up to 1 of the top 53 bits of `word`, exactly.
#[allow(
    clippy::cast_precision_loss,
    reason = "53 bits convert exactly, as the generator's do"
)]
fn unit(word: u64) -> f64 {
    (word >> 11) as f64 * f64::from_bits(0x3CA0_0000_0000_0000)
}

/// Returns the pair group `group` makes of three words, as the generator makes it.
#[allow(
    clippy::cast_precision_loss,
    reason = "each whole number is small and converts exactly"
)]
fn pair(group: u64, first: u64, second: u64, third: u64) -> (f64, f64) {
    match group {
        0 => {
            let base = ((first >> 52) % 0x7FF) << 52 | first & 0x000F_FFFF_FFFF_FFFF;
            (f64::from_bits(base), unit(second) * 80.0 - 40.0)
        }
        1 => (1.0 + (unit(first) - 0.5) * 2e-6, (unit(second) - 0.5) * 2e9),
        2 => (
            -(unit(first) * 1000.0 + 1e-3),
            (second % 601) as f64 - 300.0,
        ),
        3 => {
            let scale = 1 + third % 32;
            let exponent = (1016.0 + unit(second) * 16.0) / scale as f64;
            let sign = if third & 64 == 0 { -1.0 } else { 1.0 };
            let power = f64::from_bits((1023 + scale) << 52);
            ((1.0 + unit(first)) * power, sign * exponent)
        }
        4 => (unit(first) * 4.0, unit(second) * 16.0 - 8.0),
        5 => (
            f64::from_bits(first & 0x000F_FFFF_FFFF_FFFF),
            unit(second) * 2.0 - 1.0,
        ),
        _ => (unit(first) * 20.0 - 10.0, (second % 41) as f64 - 20.0),
    }
}

/// Returns the pairs of one group, from a splitmix64 sequence seeded by its number.
fn pairs(group: u64) -> Vec<(f64, f64)> {
    if group == 7 {
        return SPECIALS
            .iter()
            .flat_map(|&base| SPECIALS.iter().map(move |&exponent| (base, exponent)))
            .collect();
    }
    let mut state = group;
    (0..GROUP_SIZE)
        .map(|_| {
            let (next, first) = splitmix(state);
            let (next, second) = splitmix(next);
            let (next, third) = splitmix(next);
            state = next;
            pair(group, first, second, third)
        })
        .collect()
}

/// Returns the FNV-1a hash of each result of the group, as the generator hashes
/// CPython's, of the pairs whose result is no `complex`.
#[allow(clippy::float_cmp, reason = "a whole number is its own floor exactly")]
fn checksum(group: u64, fused: Option<Fused>) -> u64 {
    let mut hashed = FNV_OFFSET;
    for (base, exponent) in pairs(group) {
        if base < 0.0 && exponent.is_finite() && exponent != exponent.floor() {
            continue;
        }
        let bytes = match chosen(base, exponent, fused) {
            Ok(value) => value.to_bits().to_le_bytes().to_vec(),
            Err(Refusal::ZeroToNegative) => b"Z".to_vec(),
            Err(Refusal::Overflow) => b"O".to_vec(),
        };
        for byte in bytes {
            hashed = (hashed ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
        }
    }
    hashed
}

#[test]
fn the_plain_variant_gives_cpython_s_powers_with_glibc_s_plain_pow() {
    for (group, &expected) in (0..).zip(&cpython::PLAIN[..8]) {
        assert_eq!(checksum(group, None), expected, "group {group}");
    }
}

#[test]
fn the_fused_variant_gives_cpython_s_powers_with_glibc_s_fma_pow() {
    let fused = fused().expect("the tests run on a CPU with FMA and AVX2, as glibc fuses there");
    for (group, &expected) in (0..).zip(&cpython::FUSED[..8]) {
        assert_eq!(checksum(group, Some(fused)), expected, "group {group}");
    }
}

#[test]
fn the_edges_of_a_power_are_cpython_s() {
    let cases = [
        (2.0, 0.0, 1.0),
        (f64::NAN, 0.0, 1.0),
        (1.0, f64::NAN, 1.0),
        (-1.0, f64::INFINITY, 1.0),
        (0.5, f64::INFINITY, 0.0),
        (2.0, f64::NEG_INFINITY, 0.0),
        (-3.0, f64::INFINITY, f64::INFINITY),
        (f64::NEG_INFINITY, 3.0, f64::NEG_INFINITY),
        (f64::NEG_INFINITY, 2.0, f64::INFINITY),
        (f64::NEG_INFINITY, -3.0, -0.0),
        (f64::NEG_INFINITY, -2.0, 0.0),
        (-0.0, 3.0, -0.0),
        (-0.0, 2.0, 0.0),
        (-1.0, 3.0, -1.0),
        (-1.0, 1e300, 1.0),
        (-2.0, 3.0, -8.0),
        (-2.0, -2.0, 0.25),
        (2.0, 0.5, core::f64::consts::SQRT_2),
        (10.0, -400.0, 0.0),
    ];
    for (base, exponent, expected) in cases {
        let found = chosen(base, exponent, None).expect("a power");
        assert_eq!(found.to_bits(), expected.to_bits(), "{base} ** {exponent}");
    }
    let nan = chosen(f64::NAN, 2.0, None).expect("a power");
    assert!(nan.is_nan());
    assert!(chosen(3.0, f64::NAN, None).expect("a power").is_nan());
}

#[test]
fn zero_to_a_negative_power_and_a_power_past_the_largest_double_raise() {
    let _state = serial();
    let mut result = 0.0;
    assert!(!typy_float_pow(1.5, 2.0, &mut result));
    assert_eq!(result.to_bits(), 2.25_f64.to_bits());
    for base in [0.0, -0.0] {
        for exponent in [-1.0, -0.5, -3.0, f64::MIN] {
            assert!(typy_float_pow(base, exponent, &mut result));
            assert_eq!(reported(), "ZeroDivisionError: zero to a negative power\n");
        }
    }
    for (base, exponent) in [(1e300, 2.0), (-10.0, 309.0), (2.0, 1024.0)] {
        assert!(typy_float_pow(base, exponent, &mut result));
        assert_eq!(
            reported(),
            "OverflowError: (34, 'Numerical result out of range')\n"
        );
    }
}

/// Returns the FNV-1a hash of the bits of `pow` in the variant `arithmetic` of each pair
/// of edges, as the generator hashes the C library's.
fn edges<A: Arithmetic>(arithmetic: A) -> u64 {
    let mut hashed = FNV_OFFSET;
    for x in EDGES {
        for y in EDGES {
            for byte in pow(arithmetic, x, y).to_bits().to_le_bytes() {
                hashed = (hashed ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
            }
        }
    }
    hashed
}

#[test]
fn each_variant_of_pow_gives_glibc_s_answers_at_the_edges_of_its_branches() {
    assert_eq!(edges(Plain), cpython::PLAIN[8]);
    let fused = fused().expect("the tests run on a CPU with FMA and AVX2");
    assert_eq!(edges(fused), cpython::FUSED[8]);
}
