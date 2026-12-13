use super::super::variant::{Plain, fused};
use super::{Whole, pow, whole};

/// Returns the next value of a xorshift sequence.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// Returns `pow(x, y)` in the variant this CPU takes, as glibc chooses it.
fn chosen(x: f64, y: f64) -> f64 {
    match fused() {
        Some(fused) => pow(fused, x, y),
        None => pow(Plain, x, y),
    }
}

#[test]
fn pow_of_random_doubles_is_the_c_library_s_on_this_cpu() {
    let mut state = 0x2545_F491_4F6C_DD1D;
    for _ in 0..400_000 {
        let x = f64::from_bits(next(&mut state) >> 1);
        let y = f64::from_bits(next(&mut state) & 0xC07F_FFFF_FFFF_FFFF);
        let (found, expected) = (chosen(x, y), x.powf(y));
        assert!(
            found.to_bits() == expected.to_bits() || found.is_nan() && expected.is_nan(),
            "pow({x:e}, {y:e}) is {found:e}, not {expected:e}"
        );
    }
}

#[test]
fn a_whole_number_is_told_odd_or_even() {
    for (value, expected) in [
        (0.5, Whole::No),
        (1.0, Whole::Odd),
        (2.0, Whole::Even),
        (2.5, Whole::No),
        (9_007_199_254_740_991.0, Whole::Odd),
        (1e300, Whole::Even),
    ] {
        assert_eq!(whole(f64::to_bits(value)), expected, "{value}");
    }
}
