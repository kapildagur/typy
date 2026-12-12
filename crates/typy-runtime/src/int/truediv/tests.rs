use super::typy_int_truediv;
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::tests::serial;

/// Returns the `int` of sign `negative` whose magnitude is `limbs`.
fn number(negative: bool, limbs: &[u64]) -> u64 {
    from_limbs(negative, limbs)
}

/// Returns 2^`power` plus `plus`.
fn power_of_two(power: usize, plus: u64) -> u64 {
    let mut limbs = vec![0_u64; power / 64 + 1];
    limbs[power / 64] = 1 << (power % 64);
    limbs[0] += plus;
    number(false, &limbs)
}

/// Returns 10^`power`.
fn power_of_ten(power: usize) -> u64 {
    let mut limbs = vec![1_u64];
    for _ in 0..power {
        let mut carry = 0_u128;
        for limb in &mut limbs {
            let product = u128::from(*limb) * 10 + carry;
            *limb = u64::try_from(product & u128::from(u64::MAX)).expect("the low half");
            carry = product >> 64;
        }
        if carry > 0 {
            limbs.push(u64::try_from(carry).expect("below ten"));
        }
    }
    number(false, &limbs)
}

/// Returns `left / right`, or the exception it raised, and releases both.
fn divided(left: u64, right: u64) -> Result<f64, String> {
    let mut result = 0.0;
    let raised = typy_int_truediv(left, right, &mut result);
    typy_int_release(left);
    typy_int_release(right);
    if raised { Err(reported()) } else { Ok(result) }
}

#[test]
fn a_quotient_is_the_double_nearest_it_a_tie_to_the_even_one() {
    let _state = serial();
    let before = live();
    let cases = [
        (inline(7), inline(2), 3.5),
        (inline(-7), inline(2), -3.5),
        (inline(7), inline(-2), -3.5),
        (inline(1), inline(3), 0.333_333_333_333_333_3),
        (inline(0), inline(5), 0.0),
        (power_of_two(53, 0), inline(3), 3_002_399_751_580_330.5),
        (power_of_two(60, 1), inline(3), 3.843_071_682_022_823e17),
        (power_of_ten(30), inline(7), 1.428_571_428_571_428_5e29),
        (inline(1), power_of_ten(320), 1e-320),
        (inline(1), power_of_ten(330), 0.0),
        (power_of_ten(400), power_of_ten(100), 1e300),
        (
            power_of_two(1100, 0),
            power_of_two(80, 0),
            f64::from_bits(2043 << 52),
        ),
        (
            power_of_two(64, 2048),
            inline(1),
            18_446_744_073_709_551_616.0,
        ),
        (
            power_of_two(64, 2049),
            inline(1),
            18_446_744_073_709_555_712.0,
        ),
        (power_of_two(55, 2), inline(4), 9_007_199_254_740_992.0),
        (power_of_two(55, 6), inline(4), 9_007_199_254_740_994.0),
        (inline(1), power_of_two(1074, 0), 5e-324),
        (inline(1), power_of_two(1075, 0), 0.0),
        (inline(1), power_of_two(1076, 0), 0.0),
        (power_of_two(1024, 0), inline(2), f64::from_bits(2046 << 52)),
        // A shift of a whole limb, 64 bits, to the right.
        (
            power_of_two(150, 0),
            power_of_two(31, 0),
            f64::from_bits(1142 << 52),
        ),
    ];
    for (left, right, expected) in cases {
        assert_eq!(divided(left, right), Ok(expected), "{expected:e}");
    }
    let zero_by_negative = divided(inline(0), inline(-5)).expect("a quotient");
    assert!(zero_by_negative == 0.0 && zero_by_negative.is_sign_negative());
    assert_eq!(live(), before);
}

#[test]
fn a_divisor_of_zero_and_a_quotient_past_the_largest_double_raise() {
    let _state = serial();
    let before = live();
    assert_eq!(
        divided(power_of_ten(30), inline(0)),
        Err("ZeroDivisionError: division by zero\n".to_owned())
    );
    let too_large = "OverflowError: integer division result too large for a float\n";
    assert_eq!(
        divided(power_of_two(1025, 0), inline(2)),
        Err(too_large.to_owned())
    );
    assert_eq!(
        divided(power_of_two(1100, 0), inline(3)),
        Err(too_large.to_owned())
    );
    // 2^1024 - 2^970 is a tie between the largest double and 2^1024, which is even.
    let mut tie = vec![0_u64; 16];
    tie[15] = u64::MAX << 10;
    assert_eq!(
        divided(number(false, &tie), inline(1)),
        Err(too_large.to_owned())
    );
    assert_eq!(live(), before);
}
