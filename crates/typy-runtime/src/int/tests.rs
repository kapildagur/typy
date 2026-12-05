use super::{
    BigInt, KIND, Magnitude, from_limbs, inline, size, typy_int_add, typy_int_release,
    typy_int_retain, view,
};
use crate::alloc::{allocate, deallocate, live};
use crate::int::text::typy_str_from_int;
use crate::object::{Header, IMMORTAL};
use crate::str::typy_str_release;
use crate::tests::serial;

/// Returns the text of the `int` `word`, releasing the `str` it makes.
fn text(word: u64) -> String {
    let text = typy_str_from_int(word);
    let written = String::from_utf8(text.bytes().to_vec()).expect("ASCII");
    typy_str_release(text);
    written
}

/// Returns whether `word` holds an inline value.
fn is_inline(word: u64) -> bool {
    word & 1 == 0
}

#[test]
fn an_inline_word_holds_a_value_of_63_bits_shifted_left_by_one() {
    let (five, minus_three) = (inline(5), inline(-3));
    let positive = view(&five);
    assert!(!positive.negative);
    assert!(matches!(positive.magnitude, Magnitude::Small(5)));
    let negative = view(&minus_three);
    assert!(negative.negative);
    assert_eq!(negative.magnitude.limbs(), [3]);
}

#[test]
fn a_value_beyond_63_bits_is_a_big_integer_and_one_within_them_is_inline() {
    let _state = serial();
    let before = live();
    assert_eq!(from_limbs(false, &[]), 0);
    assert_eq!(from_limbs(false, &[5, 0]), inline(5));
    assert_eq!(from_limbs(true, &[1 << 62]), inline(-(1 << 62)));
    assert_eq!(from_limbs(false, &[(1 << 62) - 1]), inline((1 << 62) - 1));
    for (negative, limbs) in [
        (false, vec![1 << 62]),
        (true, vec![(1 << 62) + 1]),
        (false, vec![0, 1]),
    ] {
        let word = from_limbs(negative, &limbs);
        assert!(!is_inline(word));
        let value = view(&word);
        assert_eq!(
            (value.negative, value.magnitude.limbs()),
            (negative, limbs.as_slice())
        );
        typy_int_release(word);
    }
    typy_int_release(inline(7));
    assert_eq!(live(), before);
}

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
fn the_text_of_an_int_is_its_decimal_digits_with_a_sign() {
    let _state = serial();
    let before = live();
    assert_eq!(text(inline(0)), "0");
    assert_eq!(text(inline(-42)), "-42");
    assert_eq!(text(inline((1 << 62) - 1)), "4611686018427387903");
    let cases: [(bool, &[u64], &str); 3] = [
        (false, &[0, 1], "18446744073709551616"),
        (true, &[0, 1], "-18446744073709551616"),
        (
            false,
            &[13_106_511_852_580_896_775, 2],
            "50000000000000000007",
        ),
    ];
    for (negative, limbs, expected) in cases {
        let word = from_limbs(negative, limbs);
        assert_eq!(text(word), expected);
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
fn an_immortal_big_integer_is_never_freed() {
    let _state = serial();
    let pointer = allocate(size(1)).cast::<BigInt>();
    // SAFETY: the allocation holds a big integer of one limb, laid out as the code
    // generator lays out one it compiles in.
    unsafe {
        pointer.write(BigInt {
            header: Header {
                count: IMMORTAL,
                kind: KIND,
            },
            length: 1,
            capacity: 1,
            limbs: [],
        });
        std::ptr::addr_of_mut!((*pointer).limbs)
            .cast::<u64>()
            .write(1 << 63);
    }
    let word = pointer as u64 | 1;
    typy_int_release(word);
    assert_eq!(text(word), "9223372036854775808");
    // SAFETY: the allocation is the test's, and no word refers to it any more.
    unsafe { deallocate(pointer.cast::<u64>(), size(1)) };
}

#[test]
fn a_retained_big_integer_is_freed_at_its_last_release_and_an_inline_one_holds_nothing() {
    let _state = serial();
    let before = live();
    let big = from_limbs(false, &[0, 1]);
    typy_int_retain(big);
    typy_int_release(big);
    assert_eq!(live(), before + 1);
    typy_int_release(big);
    assert_eq!(live(), before);
    typy_int_retain(inline(5));
    assert_eq!(live(), before);
}
