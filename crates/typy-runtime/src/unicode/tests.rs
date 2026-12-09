use super::{decimal, printable, space, tables};

#[test]
fn the_ranges_are_non_ascii_sorted_and_apart() {
    for table in [tables::PRINTABLE, tables::SPACE] {
        assert!(table.iter().all(|&(low, high)| 0x80 <= low && low <= high));
        assert!(table.iter().all(|&(_, high)| high <= 0x10_FFFF));
        assert!(table.windows(2).all(|pair| pair[0].1 + 1 < pair[1].0));
    }
    let zeros = tables::DIGIT_ZEROS;
    assert!(zeros.iter().all(|zero| (0x80..=0x10_FFFF).contains(zero)));
    assert!(zeros.windows(2).all(|pair| pair[0] + 10 <= pair[1]));
}

#[test]
fn a_code_point_is_printable_as_str_isprintable_says() {
    let cases = [
        (0x00, false),
        (0x1F, false),
        (u32::from(b' '), true),
        (u32::from(b'~'), true),
        (0x7F, false),
        (0x80, false),
        (0xA0, false),
        (0xA1, true),
        (0xAD, false),
        (0x378, false),
        (0x4E00, true),
        (0x2028, false),
        (0xD800, false),
        (0xE000, false),
        (0xFFFD, true),
        (0x1_F600, true),
        (0xE_01EF, true),
        (0xE_01F0, false),
        (0x10_FFFF, false),
    ];
    for (code_point, expected) in cases {
        assert_eq!(printable(code_point), expected, "{code_point:x}");
    }
}

#[test]
fn a_code_point_is_white_space_as_str_isspace_says() {
    let cases = [
        (0x09, true),
        (0x0D, true),
        (0x0E, false),
        (0x1B, false),
        (0x1C, true),
        (0x1F, true),
        (0x20, true),
        (0x21, false),
        (0x80, false),
        (0x85, true),
        (0xA0, true),
        (0x1680, true),
        (0x1FFF, false),
        (0x2000, true),
        (0x200A, true),
        (0x200B, false),
        (0x3000, true),
        (0x10_FFFF, false),
    ];
    for (code_point, expected) in cases {
        assert_eq!(space(code_point), expected, "{code_point:x}");
    }
}

#[test]
fn a_decimal_digit_has_the_value_str_isdecimal_and_int_give_it() {
    let cases = [
        (0x2F, None),
        (0x30, Some(0)),
        (0x39, Some(9)),
        (0x3A, None),
        (0x80, None),
        (0x65F, None),
        (0x660, Some(0)),
        (0x669, Some(9)),
        (0x66A, None),
        (0xFF10, Some(0)),
        (0xFF19, Some(9)),
        (0x1_D7CE, Some(0)),
        (0x1_D7FF, Some(9)),
        (0x1_FBF9, Some(9)),
        (0x1_FBFA, None),
        (0x10_FFFF, None),
    ];
    for (code_point, expected) in cases {
        assert_eq!(decimal(code_point), expected, "{code_point:x}");
    }
}
