use super::{typy_int_floordiv, typy_int_mod};
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::arith::{typy_int_add, typy_int_mul};
use crate::int::compare::typy_int_compare;
use crate::int::tests::text;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::tests::serial;

/// A division of the runtime: two words in, the result through the last argument, and
/// whether it raised.
type Division = extern "C" fn(u64, u64, &mut u64) -> bool;

/// A case of division: its name, the dividend's and the divisor's limbs, and the quotient
/// and the remainder Python gives for each pair of signs.
type Case = (
    &'static str,
    &'static [u64],
    &'static [u64],
    [(&'static str, &'static str); 4],
);

/// Each dividend and divisor, as limbs least significant first, with the quotient and the
/// remainder Python gives for the four pairs of signs, `+ +`, `+ -`, `- +` and `- -`:
/// one limb, a dividend below its divisor, one divisor limb, a divisor whose top bit is
/// set, and the cases that make algorithm D add back, estimate a limb of 2^64, stop its
/// correction when the rest passes a limb, and add back after the top limb's own
/// subtraction goes below zero.
const CASES: [Case; 11] = [
    (
        "small",
        &[7],
        &[2],
        [("3", "1"), ("-4", "-1"), ("-4", "1"), ("3", "-1")],
    ),
    (
        "exact",
        &[6],
        &[3],
        [("2", "0"), ("-2", "0"), ("-2", "0"), ("2", "0")],
    ),
    (
        "zero",
        &[0],
        &[5],
        [("0", "0"), ("0", "0"), ("0", "0"), ("0", "0")],
    ),
    (
        "below",
        &[3],
        &[0, 0x0010_0000_0000],
        [
            ("0", "3"),
            ("-1", "-1267650600228229401496703205373"),
            ("-1", "1267650600228229401496703205373"),
            ("0", "-3"),
        ],
    ),
    (
        "one_limb_big",
        &[7, 0x0010_0000_0000],
        &[10],
        [
            ("126765060022822940149670320538", "3"),
            ("-126765060022822940149670320539", "-7"),
            ("-126765060022822940149670320539", "7"),
            ("126765060022822940149670320538", "-3"),
        ],
    ),
    (
        "top_bit",
        &[26, 0x8000_0000_0000_0000, 1],
        &[5, 0x8000_0000_0000_0000],
        [
            ("3", "11"),
            ("-4", "-170141183460469231731687303715884105722"),
            ("-4", "170141183460469231731687303715884105722"),
            ("3", "-11"),
        ],
    ),
    (
        "add_back",
        &[0, 0, 0x8000_0000_0000_0000, 0x7fff_ffff_ffff_ffff],
        &[1, 0, 0x8000_0000_0000_0000],
        [
            (
                "18446744073709551614",
                "3138550867693340381917894711603833208032730978158307704834",
            ),
            ("-18446744073709551615", "-18446744073709551615"),
            ("-18446744073709551615", "18446744073709551615"),
            (
                "18446744073709551614",
                "-3138550867693340381917894711603833208032730978158307704834",
            ),
        ],
    ),
    (
        "big_estimate",
        &[0, 0, 0, 0xffff_ffff_ffff_ffff],
        &[0xffff_ffff_ffff_ffff, 0xffff_ffff_ffff_ffff],
        [
            (
                "340282366920938463444927863358058659840",
                "340282366920938463444927863358058659840",
            ),
            (
                "-340282366920938463444927863358058659841",
                "-18446744073709551615",
            ),
            (
                "-340282366920938463444927863358058659841",
                "18446744073709551615",
            ),
            (
                "340282366920938463444927863358058659840",
                "-340282366920938463444927863358058659840",
            ),
        ],
    ),
    (
        "rest_break",
        &[
            0x8000_0000_0000_0000,
            0xffff_ffff_ffff_fffe,
            0xffff_ffff_ffff_ffff,
        ],
        &[0xffff_ffff_ffff_fffe, 0x8000_0000_0000_0000],
        [
            ("36893488147419103228", "119903836479112085496"),
            (
                "-36893488147419103229",
                "-170141183460469231630230211310481571846",
            ),
            (
                "-36893488147419103229",
                "170141183460469231630230211310481571846",
            ),
            ("36893488147419103228", "-119903836479112085496"),
        ],
    ),
    (
        "long",
        &[
            0x5bfa_ff1e_aaf8_b0a1,
            0x83ec_f6f6_e4a7_ae22,
            0xfd73_d97e_4476_06b6,
            0xc21a_937a_76f3_432f,
            0x1fd5_863c_3eb0_469e,
        ],
        &[0xa9c7_4345_f787_71c1, 0x0001_39e8_62f1_509b],
        [
            (
                "41718563256114071840955502877478765149365824459226790473094908",
                "5764248240696667543828448754557093",
            ),
            (
                "-41718563256114071840955502877478765149365824459226790473094909",
                "-602557520212360441912986384666908",
            ),
            (
                "-41718563256114071840955502877478765149365824459226790473094909",
                "602557520212360441912986384666908",
            ),
            (
                "41718563256114071840955502877478765149365824459226790473094908",
                "-5764248240696667543828448754557093",
            ),
        ],
    ),
    (
        "add_back_by_carry",
        &[
            0xffff_ffff_ffff_ffff,
            0x0acb_a4b2_1531_16fa,
            0xffff_ffff_ffff_fffe,
            0x8000_0000_0000_0001,
            0xffff_ffff_ffff_ffff,
        ],
        &[
            0xffff_ffff_ffff_ffff,
            0x8000_0000_0000_0001,
            0x8000_0000_0000_0000,
        ],
        [
            (
                "680564733841876926871408982642407768063",
                "2226185041630578198737724333496526176254",
            ),
            (
                "-680564733841876926871408982642407768064",
                "-3138550867693340379861850853433724241082034180598794289153",
            ),
            (
                "-680564733841876926871408982642407768064",
                "3138550867693340379861850853433724241082034180598794289153",
            ),
            (
                "680564733841876926871408982642407768063",
                "-2226185041630578198737724333496526176254",
            ),
        ],
    ),
];

/// Returns the text of `division` of `left` by `right`, or of the exception it raised,
/// releasing every word it makes.
fn divided(division: Division, left: u64, right: u64) -> String {
    let mut result = 0;
    if division(left, right, &mut result) {
        return reported();
    }
    let written = text(result);
    typy_int_release(result);
    written
}

#[test]
fn floor_division_and_modulo_give_python_s_results_for_each_pair_of_signs() {
    let _state = serial();
    let before = live();
    for (name, a, b, expected) in CASES {
        let signs = [(false, false), (false, true), (true, false), (true, true)];
        for ((negative_a, negative_b), (quotient, remainder)) in signs.into_iter().zip(expected) {
            let (left, right) = (from_limbs(negative_a, a), from_limbs(negative_b, b));
            assert_eq!(
                divided(typy_int_floordiv, left, right),
                quotient,
                "{name} {negative_a} {negative_b}"
            );
            assert_eq!(
                divided(typy_int_mod, left, right),
                remainder,
                "{name} {negative_a} {negative_b}"
            );
            typy_int_release(left);
            typy_int_release(right);
        }
    }
    assert_eq!(live(), before);
}

#[test]
fn a_divisor_of_zero_raises_zero_division_error() {
    let _state = serial();
    let big = from_limbs(true, &[1, 2, 3]);
    for division in [typy_int_floordiv as Division, typy_int_mod] {
        for left in [inline(7), 0, big] {
            assert_eq!(
                divided(division, left, 0),
                "ZeroDivisionError: division by zero\n"
            );
        }
    }
    typy_int_release(big);
}

/// Returns the next number of the xorshift generator `state`.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn the_quotient_times_the_divisor_plus_the_remainder_is_the_dividend() {
    let _state = serial();
    let before = live();
    let mut state = 0x9e37_79b9_7f4a_7c15;
    let edges = [0, 1, u64::MAX, u64::MAX - 1, 1 << 63, (1 << 63) - 1];
    for round in 0..4000_u64 {
        let mut limb = || {
            let pick = next(&mut state);
            match pick % 4 {
                0 => edges[usize::try_from(pick >> 8).unwrap_or(0) % edges.len()],
                _ => next(&mut state),
            }
        };
        let a: Vec<u64> = (0..=round % 6).map(|_| limb()).collect();
        let mut b: Vec<u64> = (0..=round % 4).map(|_| limb()).collect();
        if b.iter().all(|&limb| limb == 0) {
            b[0] = 1;
        }
        let (left, right) = (
            from_limbs(round & 1 == 1, &a),
            from_limbs(round & 2 == 2, &b),
        );
        let (mut quotient, mut remainder) = (0, 0);
        assert!(!typy_int_floordiv(left, right, &mut quotient));
        assert!(!typy_int_mod(left, right, &mut remainder));
        let product = typy_int_mul(quotient, right);
        let total = typy_int_add(product, remainder);
        assert_eq!(typy_int_compare(total, left), 0, "{a:?} {b:?}");
        // The remainder is zero or of the divisor's sign, and smaller than it.
        let sign = |word| typy_int_compare(word, 0).signum();
        let (r, d) = (sign(remainder), sign(right));
        assert!(r == 0 || r == d, "{a:?} {b:?}");
        let order = typy_int_compare(remainder, right).signum();
        assert!(r == 0 || order == -d, "{a:?} {b:?}");
        for word in [left, right, quotient, remainder, product, total] {
            typy_int_release(word);
        }
    }
    assert_eq!(live(), before);
}
