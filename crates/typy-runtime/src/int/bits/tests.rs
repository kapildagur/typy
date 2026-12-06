use super::{typy_int_and, typy_int_invert, typy_int_or, typy_int_xor};
use crate::alloc::live;
use crate::int::tests::text;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::tests::serial;

/// Returns the text of `operation` on the `int` values of `left` and `right`, each a
/// sign and limbs, releasing every word it makes.
fn result(
    operation: extern "C" fn(u64, u64) -> u64,
    left: (bool, &[u64]),
    right: (bool, &[u64]),
) -> String {
    let (left, right) = (from_limbs(left.0, left.1), from_limbs(right.0, right.1));
    let word = operation(left, right);
    let written = text(word);
    for word in [left, right, word] {
        typy_int_release(word);
    }
    written
}

#[test]
fn each_operation_gives_python_s_result_for_each_pair_of_signs() {
    let _state = serial();
    let before = live();
    let cases: [(extern "C" fn(u64, u64) -> u64, [&str; 4]); 3] = [
        (typy_int_and, ["8", "0", "4", "-12"]),
        (typy_int_or, ["14", "-2", "-2", "-10"]),
        (typy_int_xor, ["6", "-2", "-6", "2"]),
    ];
    for (operation, expected) in cases {
        let given = [
            text_of(operation, 12, 10),
            text_of(operation, -12, 10),
            text_of(operation, 12, -10),
            text_of(operation, -12, -10),
        ];
        assert_eq!(given, expected.map(str::to_owned));
    }
    assert_eq!(live(), before);
}

/// Returns the text of `operation` on two inline values.
fn text_of(operation: extern "C" fn(u64, u64) -> u64, left: i64, right: i64) -> String {
    let word = operation(inline(left), inline(right));
    let written = text(word);
    typy_int_release(word);
    written
}

#[test]
fn a_big_operand_is_read_in_two_s_complement_beyond_its_last_limb() {
    let _state = serial();
    let before = live();
    let two_to_64: &[u64] = &[0, 1];
    let below: &[u64] = &[u64::MAX];
    assert_eq!(result(typy_int_and, (false, two_to_64), (false, &[1])), "0");
    assert_eq!(
        result(typy_int_and, (true, two_to_64), (false, &[u64::MAX, 3])),
        "55340232221128654848"
    );
    assert_eq!(result(typy_int_or, (true, two_to_64), (false, below)), "-1");
    assert_eq!(
        result(typy_int_or, (false, two_to_64), (false, &[1])),
        "18446744073709551617"
    );
    assert_eq!(
        result(typy_int_xor, (true, &[1 << 63]), (false, &[1 << 63])),
        "-18446744073709551616"
    );
    assert_eq!(
        result(typy_int_xor, (true, two_to_64), (true, two_to_64)),
        "0"
    );
    assert_eq!(live(), before);
}

#[test]
fn an_inversion_is_the_negation_less_one() {
    let _state = serial();
    let before = live();
    let cases: [(bool, &[u64], &str); 5] = [
        (false, &[0, 1], "-18446744073709551617"),
        (true, &[0, 1], "18446744073709551615"),
        (
            false,
            &[u64::MAX, u64::MAX],
            "-340282366920938463463374607431768211456",
        ),
        (true, &[1 << 62], "4611686018427387903"),
        (false, &[5], "-6"),
    ];
    for (negative, limbs, expected) in cases {
        let word = from_limbs(negative, limbs);
        let inverted = typy_int_invert(word);
        assert_eq!(text(inverted), expected);
        for word in [word, inverted] {
            typy_int_release(word);
        }
    }
    assert_eq!(live(), before);
}
