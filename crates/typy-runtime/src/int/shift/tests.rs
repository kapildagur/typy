use super::{typy_int_lshift, typy_int_rshift};
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::tests::text;
use crate::int::{from_limbs, typy_int_release};
use crate::tests::serial;

/// A shift of the runtime: two words in, the result through the last argument, and
/// whether it raised.
type Shift = extern "C" fn(u64, u64, &mut u64) -> bool;

/// Returns the word of the `int` of sign `negative` and magnitude `magnitude`.
fn int(negative: bool, magnitude: u128) -> u64 {
    #[allow(clippy::cast_possible_truncation, reason = "the magnitude's two limbs")]
    let limbs = [magnitude as u64, (magnitude >> 64) as u64];
    from_limbs(negative, &limbs)
}

/// Returns the text of `shift` of `left` by `count`, each a sign and a magnitude, or of
/// the exception it raised, releasing every word it makes.
fn shifted(shift: Shift, left: (bool, u128), count: (bool, u128)) -> String {
    let (left, count) = (int(left.0, left.1), int(count.0, count.1));
    let mut result = 0;
    let written = if shift(left, count, &mut result) {
        reported()
    } else {
        let written = text(result);
        typy_int_release(result);
        written
    };
    typy_int_release(left);
    typy_int_release(count);
    written
}

#[test]
fn a_left_shift_multiplies_by_a_power_of_two_in_each_form() {
    let _state = serial();
    let before = live();
    let big = 1 << 100;
    for (left, count, expected) in [
        ((false, 1), 0, "1"),
        ((false, 1), 1, "2"),
        ((false, 3), 62, "13835058055282163712"),
        ((true, 3), 62, "-13835058055282163712"),
        ((false, 5), 64, "92233720368547758080"),
        ((false, big), 3, "10141204801825835211973625643008"),
        (
            (true, big),
            65,
            "-46768052394588893382517914646921056628989841375232",
        ),
        ((false, 0), big, "0"),
        ((false, 0), 5, "0"),
        ((true, 1), 127, "-170141183460469231731687303715884105728"),
    ] {
        assert_eq!(
            shifted(typy_int_lshift, left, (false, count)),
            expected,
            "{left:?} << {count}"
        );
    }
    assert_eq!(live(), before);
}

#[test]
fn a_right_shift_divides_by_a_power_of_two_rounding_towards_negative_infinity() {
    let _state = serial();
    let before = live();
    let big = 1 << 100;
    for (left, count, expected) in [
        ((false, 7), 1, "3"),
        ((true, 7), 1, "-4"),
        ((true, 1), 1, "-1"),
        ((true, 8), 3, "-1"),
        ((true, 9), 3, "-2"),
        ((false, big), 99, "2"),
        ((true, big), 99, "-2"),
        ((true, big + 1), 99, "-3"),
        ((false, 1 << 127), 64, "9223372036854775808"),
        ((true, u128::MAX), 64, "-18446744073709551616"),
        ((false, 5), big, "0"),
        ((true, 5), big, "-1"),
        ((false, 5), 200, "0"),
        ((true, 5), 200, "-1"),
        ((true, big), 0, "-1267650600228229401496703205376"),
        ((false, big + 5), 64, "68719476736"),
    ] {
        assert_eq!(
            shifted(typy_int_rshift, left, (false, count)),
            expected,
            "{left:?} >> {count}"
        );
    }
    assert_eq!(live(), before);
}

#[test]
fn a_negative_count_raises_value_error_and_a_huge_one_overflow_or_memory_error() {
    let _state = serial();
    let before = live();
    for (shift, left, count, expected) in [
        (
            typy_int_lshift as Shift,
            (false, 1),
            (true, 1),
            "ValueError: negative shift count\n",
        ),
        (
            typy_int_lshift,
            (false, 0),
            (true, 1 << 100),
            "ValueError: negative shift count\n",
        ),
        (
            typy_int_rshift,
            (false, 0),
            (true, 1),
            "ValueError: negative shift count\n",
        ),
        (
            typy_int_lshift,
            (false, 1),
            (false, 1 << 63),
            "OverflowError: too many digits in integer\n",
        ),
        (
            typy_int_lshift,
            (true, 3),
            (false, 1 << 40),
            "MemoryError\n",
        ),
    ] {
        assert_eq!(shifted(shift, left, count), expected, "{left:?} {count:?}");
    }
    assert_eq!(live(), before);
}
