use core::cmp::Ordering;

use super::{magnitudes, typy_int_compare, typy_int_max, typy_int_min};
use crate::alloc::live;
use crate::int::tests::text;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::tests::serial;

/// The largest inline value, 2^62 - 1, and the smallest, -2^62.
const MAX: i64 = (1 << 62) - 1;
const MIN: i64 = -(1 << 62);

/// An `int` value as its sign, negative when true, and its limbs.
type Value<'limbs> = (bool, &'limbs [u64]);

/// Returns how the `int` values `left` and `right` order, releasing every word it makes.
fn order(left: Value<'_>, right: Value<'_>) -> i32 {
    let (left, right) = (from_limbs(left.0, left.1), from_limbs(right.0, right.1));
    let found = typy_int_compare(left, right);
    typy_int_release(left);
    typy_int_release(right);
    found
}

#[test]
fn inline_values_order_as_their_values_do() {
    let cases: [(i64, i64, i32); 8] = [
        (1, 2, -1),
        (2, 1, 1),
        (5, 5, 0),
        (0, 0, 0),
        (-3, 2, -1),
        (2, -3, 1),
        (-3, -2, -1),
        (MIN, MAX, -1),
    ];
    for (left, right, expected) in cases {
        assert_eq!(
            typy_int_compare(inline(left), inline(right)),
            expected,
            "{left} and {right}"
        );
    }
}

#[test]
fn a_big_value_orders_beyond_every_inline_value_of_its_sign() {
    let _state = serial();
    let before = live();
    let max = MAX.cast_unsigned();
    let min = MIN.unsigned_abs();
    let cases: [(Value<'_>, Value<'_>, i32); 6] = [
        ((false, &[max + 1]), (false, &[max]), 1),
        ((false, &[max]), (false, &[max + 1]), -1),
        ((true, &[min + 1]), (true, &[min]), -1),
        ((true, &[min]), (true, &[min + 1]), 1),
        ((false, &[0, 1]), (true, &[5]), 1),
        ((true, &[0, 1]), (false, &[5]), -1),
    ];
    for (left, right, expected) in cases {
        assert_eq!(order(left, right), expected, "{left:?} and {right:?}");
    }
    assert_eq!(live(), before);
}

#[test]
fn big_values_order_by_sign_then_by_magnitude() {
    let _state = serial();
    let before = live();
    let cases: [(Value<'_>, Value<'_>, i32); 8] = [
        ((false, &[0, 1]), (false, &[0, 2]), -1),
        ((false, &[0, 0, 1]), (false, &[5, u64::MAX]), 1),
        ((true, &[0, 1]), (true, &[0, 2]), 1),
        ((true, &[0, 0, 1]), (true, &[5, u64::MAX]), -1),
        ((false, &[7, 1]), (true, &[7, 1]), 1),
        ((true, &[7, 1]), (false, &[7, 1]), -1),
        ((false, &[7, 1]), (false, &[7, 1]), 0),
        ((true, &[7, 1]), (true, &[7, 1]), 0),
    ];
    for (left, right, expected) in cases {
        assert_eq!(order(left, right), expected, "{left:?} and {right:?}");
    }
    assert_eq!(live(), before);
}

#[test]
fn magnitudes_ignore_their_high_zero_limbs() {
    assert_eq!(magnitudes(&[1, 0, 0], &[1]), Ordering::Equal);
    assert_eq!(magnitudes(&[0], &[]), Ordering::Equal);
    assert_eq!(magnitudes(&[2, 0], &[1, 0, 0]), Ordering::Greater);
}

#[test]
fn min_and_max_give_one_operand_with_a_new_reference_the_left_of_equal_values() {
    let _state = serial();
    let before = live();
    let big = from_limbs(false, &[0, 1]);
    let negative = from_limbs(true, &[0, 1]);
    let equal = from_limbs(false, &[0, 1]);
    let cases: [(u64, u64, u64, u64); 5] = [
        (inline(3), big, inline(3), big),
        (big, inline(3), inline(3), big),
        (negative, big, negative, big),
        (big, negative, negative, big),
        (big, equal, big, big),
    ];
    for (left, right, smaller, larger) in cases {
        let (min, max) = (typy_int_min(left, right), typy_int_max(left, right));
        assert_eq!(
            (min, max),
            (smaller, larger),
            "{} and {}",
            text(left),
            text(right)
        );
        typy_int_release(min);
        typy_int_release(max);
    }
    assert_eq!(typy_int_max(equal, big), equal);
    typy_int_release(equal);
    assert_eq!(live(), before + 3);
    for word in [big, negative, equal] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}
