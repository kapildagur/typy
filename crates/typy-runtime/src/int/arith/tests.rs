use super::{typy_int_abs, typy_int_add, typy_int_mul, typy_int_neg, typy_int_sub};
use crate::alloc::live;
use crate::int::tests::text;
use crate::int::{from_limbs, inline, typy_int_release, view};
use crate::tests::serial;

#[test]
fn a_sum_is_the_value_python_gives_in_each_form() {
    let _state = serial();
    let before = live();
    let max = (1 << 62) - 1;
    let cases: [(u64, u64, &str); 6] = [
        (inline(1), inline(2), "3"),
        (inline(max), inline(1), "4611686018427387904"),
        (inline(-(1 << 62)), inline(-1), "-4611686018427387905"),
        (inline(-5), inline(3), "-2"),
        (inline(3), inline(-5), "-2"),
        (inline(5), inline(-5), "0"),
    ];
    for (left, right, expected) in cases {
        let sum = typy_int_add(left, right);
        assert_eq!(text(sum), expected);
        typy_int_release(sum);
    }
    let big = from_limbs(false, &[u64::MAX, u64::MAX, 7]);
    let bigger = typy_int_add(big, inline(1));
    assert_eq!(view(&bigger).magnitude.limbs(), [0, 0, 8]);
    let negated = from_limbs(true, &[0, 0, 8]);
    assert_eq!(typy_int_add(bigger, negated), 0);
    let smaller = typy_int_add(inline(-1), big);
    assert_eq!(
        view(&smaller).magnitude.limbs(),
        [u64::MAX - 1, u64::MAX, 7]
    );
    for word in [big, bigger, negated, smaller] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}

#[test]
fn a_sum_takes_its_limbs_from_the_longer_operand_and_borrows_across_zero_limbs() {
    let _state = serial();
    let before = live();
    let big = from_limbs(false, &[0, 0, 1]);
    let longer_right = typy_int_add(inline(1), big);
    assert_eq!(view(&longer_right).magnitude.limbs(), [1, 0, 1]);
    let borrowed = typy_int_add(big, inline(-1));
    assert_eq!(view(&borrowed).magnitude.limbs(), [u64::MAX, u64::MAX]);
    for word in [big, longer_right, borrowed] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}

#[test]
fn a_difference_is_the_value_python_gives_in_each_form() {
    let _state = serial();
    let before = live();
    let (max, min) = ((1 << 62) - 1, -(1 << 62));
    let two_to_64 = from_limbs(false, &[0, 1]);
    let cases: [(u64, u64, &str); 8] = [
        (inline(7), inline(3), "4"),
        (inline(3), inline(7), "-4"),
        (inline(5), inline(5), "0"),
        (inline(0), inline(0), "0"),
        (inline(min), inline(1), "-4611686018427387905"),
        (inline(max), inline(-1), "4611686018427387904"),
        (two_to_64, inline(1), "18446744073709551615"),
        (inline(1), two_to_64, "-18446744073709551615"),
    ];
    for (left, right, expected) in cases {
        let difference = typy_int_sub(left, right);
        assert_eq!(text(difference), expected);
        typy_int_release(difference);
    }
    let one_less = from_limbs(false, &[u64::MAX]);
    assert_eq!(typy_int_sub(two_to_64, one_less), inline(1));
    assert_eq!(typy_int_sub(two_to_64, two_to_64), 0);
    for word in [two_to_64, one_less] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}

#[test]
fn a_product_is_the_value_python_gives_in_each_form() {
    let _state = serial();
    let before = live();
    let two_to_31 = 1 << 31;
    let two_to_64 = from_limbs(false, &[0, 1]);
    let cases: [(u64, u64, &str); 9] = [
        (inline(7), inline(3), "21"),
        (inline(-7), inline(3), "-21"),
        (inline(-7), inline(-3), "21"),
        (inline(0), inline(-3), "0"),
        (
            inline(-two_to_31),
            inline(two_to_31),
            "-4611686018427387904",
        ),
        (inline(two_to_31), inline(two_to_31), "4611686018427387904"),
        (two_to_64, inline(-1), "-18446744073709551616"),
        (
            two_to_64,
            two_to_64,
            "340282366920938463463374607431768211456",
        ),
        (two_to_64, inline(0), "0"),
    ];
    for (left, right, expected) in cases {
        let product = typy_int_mul(left, right);
        assert_eq!(text(product), expected);
        typy_int_release(product);
    }
    typy_int_release(two_to_64);
    assert_eq!(live(), before);
}

#[test]
fn a_product_carries_each_limb_into_the_next() {
    let _state = serial();
    let before = live();
    let all_ones = from_limbs(false, &[u64::MAX, u64::MAX]);
    let square = typy_int_mul(all_ones, all_ones);
    assert_eq!(
        view(&square).magnitude.limbs(),
        [1, 0, u64::MAX - 1, u64::MAX]
    );
    for word in [all_ones, square] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}

#[test]
fn a_negation_turns_the_sign_and_leaves_the_inline_range_only_from_its_smallest_value() {
    let _state = serial();
    let before = live();
    let smallest = inline(-(1 << 62));
    let beyond = typy_int_neg(smallest);
    assert_eq!(text(beyond), "4611686018427387904");
    let back = typy_int_neg(beyond);
    assert_eq!(back, smallest);
    let two_to_64 = from_limbs(true, &[0, 1]);
    let positive = typy_int_neg(two_to_64);
    assert_eq!(text(positive), "18446744073709551616");
    assert_eq!(typy_int_neg(inline(5)), inline(-5));
    for word in [beyond, two_to_64, positive] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}

#[test]
fn an_absolute_value_copies_only_a_negative_big_integer() {
    let _state = serial();
    let before = live();
    let beyond = typy_int_abs(inline(-(1 << 62)));
    assert_eq!(text(beyond), "4611686018427387904");
    let negative = from_limbs(true, &[0, 1]);
    let positive = typy_int_abs(negative);
    assert_eq!(text(positive), "18446744073709551616");
    assert_eq!(live(), before + 3);
    // A value that is not negative is itself, with one more reference to release.
    assert_eq!(typy_int_abs(positive), positive);
    assert_eq!(typy_int_abs(inline(5)), inline(5));
    assert_eq!(live(), before + 3);
    for word in [beyond, negative, positive, positive] {
        typy_int_release(word);
    }
    assert_eq!(live(), before);
}

#[test]
fn a_power_is_the_value_python_gives_by_squaring() {
    let _state = serial();
    let before = live();
    let big = from_limbs(false, &[0, 1]);
    let bigger = from_limbs(false, &[1, 1]);
    let cases: [(u64, u64, &str); 9] = [
        (inline(2), inline(10), "1024"),
        (inline(-3), inline(5), "-243"),
        (inline(0), inline(0), "1"),
        (inline(7), inline(0), "1"),
        (inline(2), inline(100), "1267650600228229401496703205376"),
        (inline(1), big, "1"),
        (inline(-1), bigger, "-1"),
        (big, inline(2), "340282366920938463463374607431768211456"),
        (inline(10), inline(1), "10"),
    ];
    for (base, exponent, expected) in cases {
        let power = super::typy_int_pow(base, exponent);
        assert_eq!(text(power), expected);
        typy_int_release(power);
    }
    typy_int_release(big);
    typy_int_release(bigger);
    assert_eq!(live(), before);
}
