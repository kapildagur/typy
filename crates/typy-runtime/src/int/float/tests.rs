use super::{typy_float_compare_int, typy_float_from_int};
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::tests::serial;

/// Returns the `int` 2^`power`, plus `plus`, of sign `negative`.
fn power_of_two(power: usize, plus: u64, negative: bool) -> u64 {
    let mut limbs = vec![0_u64; power / 64 + 1];
    limbs[power / 64] = 1 << (power % 64);
    limbs[0] += plus;
    from_limbs(negative, &limbs)
}

/// Returns the `float` nearest `word`, or the exception it raised, and releases `word`.
fn converted(word: u64) -> Result<f64, String> {
    let mut result = 0.0;
    let raised = typy_float_from_int(word, &mut result);
    typy_int_release(word);
    if raised { Err(reported()) } else { Ok(result) }
}

#[test]
fn an_int_converts_to_the_nearest_double_a_tie_to_the_even_one() {
    let _state = serial();
    let before = live();
    let two_64 = 18_446_744_073_709_551_616.0;
    let cases = [
        (inline(0), 0.0),
        (inline(7), 7.0),
        (inline(-7), -7.0),
        (power_of_two(53, 1, false), 9_007_199_254_740_992.0),
        (power_of_two(64, 1, false), two_64),
        (power_of_two(64, 2048, false), two_64),
        (power_of_two(64, 2049, false), 18_446_744_073_709_555_712.0),
        (power_of_two(64, 6144, false), 18_446_744_073_709_559_808.0),
        (power_of_two(64, 6144, true), -18_446_744_073_709_559_808.0),
        (power_of_two(1023, 0, false), f64::from_bits(2046 << 52)),
    ];
    for (word, expected) in cases {
        assert_eq!(converted(word), Ok(expected), "{expected:e}");
    }
    // 2^1024 - 2^971, whose 53 highest bits are set, is the largest double.
    let mut largest = vec![0_u64; 16];
    largest[15] = u64::MAX << 11;
    assert_eq!(converted(from_limbs(false, &largest)), Ok(f64::MAX));
    let refused = "OverflowError: int too large to convert to float\n".to_owned();
    // 2^970 more is a tie, whose even neighbour is 2^1024, past the largest double.
    largest[15] |= 1 << 10;
    assert_eq!(converted(from_limbs(false, &largest)), Err(refused.clone()));
    assert_eq!(converted(power_of_two(1024, 0, true)), Err(refused));
    assert_eq!(live(), before);
}

#[test]
fn a_float_and_an_int_compare_exactly() {
    let _state = serial();
    let before = live();
    let two_53 = 9_007_199_254_740_992.0;
    let cases = [
        (two_53, power_of_two(53, 1, false), -1),
        (two_53, power_of_two(53, 0, false), 0),
        (1e308, power_of_two(1400, 0, false), -1),
        (f64::INFINITY, power_of_two(1400, 0, false), 1),
        (f64::NEG_INFINITY, power_of_two(1400, 0, true), -1),
        (-1e308, power_of_two(1400, 0, true), 1),
        (f64::from_bits(2019 << 52), power_of_two(996, 0, false), 0),
        (f64::from_bits(2019 << 52), power_of_two(996, 1, false), -1),
        (0.5, inline(1), -1),
        (1.5, inline(1), 1),
        (1.0, inline(1), 0),
        (3.0, inline(3), 0),
        (3.5, inline(3), 1),
        (3.5, inline(4), -1),
        (-2.5, inline(-2), -1),
        (-2.5, inline(3), -1),
        (2.5, inline(-3), 1),
        (-0.0, inline(0), 0),
        (0.0, inline(-1), 1),
        (1e-300, inline(0), 1),
        (-1e-300, inline(0), -1),
        (5e-324, inline(1), -1),
        (f64::NAN, inline(1), 2),
    ];
    for (value, word, expected) in cases {
        assert_eq!(typy_float_compare_int(value, word), expected, "{value:e}");
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}
