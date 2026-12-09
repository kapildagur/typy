use super::{printable, tables};

#[test]
fn the_printable_ranges_are_non_ascii_sorted_and_apart() {
    let table = tables::PRINTABLE;
    assert!(table.iter().all(|&(low, high)| 0x80 <= low && low <= high));
    assert!(table.iter().all(|&(_, high)| high <= 0x10_FFFF));
    assert!(table.windows(2).all(|pair| pair[0].1 + 1 < pair[1].0));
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
