use std::cmp::Ordering;

use proptest::prelude::*;

use super::Integer;

fn parsed(digits: &str, radix: u32) -> Integer {
    Integer::from_digits(digits, radix)
}

/// 2^63 - 1, the largest value the runtime holds inline.
const LARGEST_INLINE: &str = "9223372036854775807";

#[test]
fn a_value_below_two_to_the_sixty_three_is_inline() {
    let largest = parsed(LARGEST_INLINE, 10);
    assert!(largest.is_inline());
    assert_eq!(largest.limbs(), [(1 << 63) - 1]);
    let next = parsed("9223372036854775808", 10);
    assert!(!next.is_inline());
    assert_eq!(next.limbs(), [1 << 63]);
}

#[test]
fn zero_is_one_inline_limb_however_it_is_written() {
    for (digits, radix) in [("0", 10), ("000", 10), ("", 10), ("0", 16), ("00", 2)] {
        let zero = parsed(digits, radix);
        assert!(zero.is_inline(), "{digits}");
        assert_eq!(zero.limbs(), [0], "{digits}");
    }
}

#[test]
fn a_value_past_sixty_four_bits_takes_more_limbs() {
    let value = parsed("18446744073709551616", 10);
    assert_eq!(value.limbs(), [0, 1]);
    assert_eq!(value.to_u64(), None);
    assert_eq!(parsed("ffffffffffffffff", 16).to_u64(), Some(u64::MAX));
}

#[test]
fn each_radix_reads_its_digits() {
    for (digits, radix) in [
        ("11111111", 2),
        ("377", 8),
        ("255", 10),
        ("ff", 16),
        ("FF", 16),
    ] {
        assert_eq!(parsed(digits, radix).to_u64(), Some(255), "{digits}");
    }
}

#[test]
fn octal_digits_cross_from_one_limb_into_the_next() {
    // 22 octal digits hold 66 bits, so the 22nd digit's bits fall in two limbs.
    assert_eq!(parsed(&"7".repeat(22), 8).limbs(), [u64::MAX, 3]);
}

#[test]
fn a_value_of_many_limbs_is_written_in_decimal() {
    let two_to_the_128 = parsed(&format!("1{}", "0".repeat(32)), 16);
    assert_eq!(
        two_to_the_128.to_string(),
        "340282366920938463463374607431768211456"
    );
    for digits in [
        "1".repeat(100),
        format!("1{}1", "0".repeat(37)),
        format!("9{}", "0".repeat(57)),
    ] {
        assert_eq!(parsed(&digits, 10).to_string(), digits);
    }
}

#[test]
fn integers_order_by_value() {
    let values = [
        "0",
        "1",
        LARGEST_INLINE,
        "9223372036854775808",
        "18446744073709551616",
        "18446744073709551617",
        "36893488147419103232",
    ]
    .map(|digits| parsed(digits, 10));
    for pair in values.windows(2) {
        assert_eq!(pair[0].cmp(&pair[1]), Ordering::Less, "{pair:?}");
        assert_eq!(pair[1].partial_cmp(&pair[0]), Some(Ordering::Greater));
    }
    assert_eq!(values[3].cmp(&values[3].clone()), Ordering::Equal);
}

#[test]
fn a_u64_converts_to_the_form_its_digits_parse_to() {
    for value in [0, 1, (1 << 63) - 1, 1 << 63, u64::MAX] {
        assert_eq!(Integer::from(value), parsed(&value.to_string(), 10));
    }
}

#[test]
fn a_character_that_is_no_digit_counts_as_zero() {
    assert_eq!(parsed("1x", 10).to_u64(), Some(10));
    assert_eq!(parsed("1g", 16).to_u64(), Some(16));
}

proptest! {
    #[test]
    fn every_radix_reads_the_value_decimal_writes(value in any::<u128>()) {
        let expected = value.to_string();
        for (digits, radix) in [
            (format!("{value:b}"), 2),
            (format!("{value:o}"), 8),
            (value.to_string(), 10),
            (format!("{value:x}"), 16),
        ] {
            let integer = parsed(&digits, radix);
            prop_assert_eq!(integer.to_string(), expected.clone());
            prop_assert_eq!(integer.is_inline(), value < 1 << 63);
        }
    }

    #[test]
    fn integers_order_as_their_values(left in any::<u128>(), right in any::<u128>()) {
        let order = parsed(&left.to_string(), 10).cmp(&parsed(&right.to_string(), 10));
        prop_assert_eq!(order, left.cmp(&right));
    }
}
