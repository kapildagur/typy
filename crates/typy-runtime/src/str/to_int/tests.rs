use super::typy_str_to_int;
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::str::from_int::typy_str_from_int_whole;
use crate::str::{Str, typy_str_release};
use crate::tests::serial;

/// Returns the `str` of `text`.
fn text(text: &str) -> Str {
    Str::of(text.as_bytes(), text.chars().count(), text.is_ascii())
}

/// Returns `int(text, base)` in decimal, or the exception it raised.
fn parsed(value: &str, base: u64) -> String {
    let value = text(value);
    let mut result = 0;
    let raised = typy_str_to_int(value, base, &mut result);
    typy_str_release(value);
    if raised {
        return reported();
    }
    let digits = typy_str_from_int_whole(result);
    let written = String::from_utf8(digits.bytes().to_vec()).expect("ASCII digits");
    typy_str_release(digits);
    typy_int_release(result);
    written
}

#[test]
fn a_text_of_digits_in_a_base_is_its_int() {
    let _state = serial();
    let before = live();
    let cases = [
        ("12", 10, "12"),
        (" -7 ", 10, "-7"),
        ("+0", 10, "0"),
        ("-0", 10, "0"),
        ("1_000", 10, "1000"),
        ("\u{661}\u{662}", 10, "12"),
        ("\u{a0}12\u{2003}", 10, "12"),
        ("\t\n\x0b\x0c\r5 ", 10, "5"),
        ("0x1f", 16, "31"),
        ("0x_1f", 16, "31"),
        ("1f", 16, "31"),
        ("0b101", 0, "5"),
        ("000", 0, "0"),
        ("0_0", 0, "0"),
        ("z", 36, "35"),
        ("Z", 36, "35"),
        ("0o17", 8, "15"),
        ("0o17", 0, "15"),
        ("42", 0, "42"),
        ("0X1F", 0, "31"),
        ("-0x_1", 0, "-1"),
        ("\u{660}x1f", 16, "31"),
        ("0", 16, "0"),
        ("999999999999999999", 10, "999999999999999999"),
        ("9999999999999999999", 10, "9999999999999999999"),
        (
            "9999999999999999999999999999999999999999",
            10,
            "9999999999999999999999999999999999999999",
        ),
        ("-7777777777777777777777777", 8, "-37778931862957161709567"),
        (
            "ffffffffffffffffffffffffffffffffffffffff",
            16,
            "1461501637330902918203684832716283019655932542975",
        ),
        (
            "vvvvvvvvvvvvvvvvvvvvvvvvvvvvvv",
            32,
            "1427247692705959881058285969449495136382746623",
        ),
        (
            "zzzzzzzzzzzzzzzzzzzz",
            36,
            "13367494538843734067838845976575",
        ),
    ];
    for (value, base, expected) in cases {
        assert_eq!(parsed(value, inline(base)), expected, "{value:?} {base}");
    }
    let ones = "1".repeat(70);
    assert_eq!(parsed(&ones, inline(2)), "1180591620717411303423");
    let limit = "1".repeat(4300);
    assert_eq!(parsed(&limit, inline(10)), limit);
    assert_eq!(parsed(&"f".repeat(5000), inline(16)).len(), 6021);
    assert_eq!(live(), before);
}

#[test]
fn an_invalid_text_raises_value_error_quoting_its_repr() {
    let _state = serial();
    let before = live();
    let cases = [
        ("_1", 10, "'_1'"),
        ("1_", 10, "'1_'"),
        ("1__0", 10, "'1__0'"),
        ("", 10, "''"),
        (" ", 10, "' '"),
        ("+", 10, "'+'"),
        ("1 2", 10, "'1 2'"),
        ("1\0", 10, "'1\\x00'"),
        ("\x1c5", 10, "'\\x1c5'"),
        ("0x1f", 10, "'0x1f'"),
        ("7", 7, "'7'"),
        ("010", 0, "'010'"),
        ("0x", 16, "'0x'"),
        ("0x__1", 16, "'0x__1'"),
        ("5?", 10, "'5?'"),
        ("\u{66b}", 10, "'\u{66b}'"),
    ];
    for (value, base, quoted) in cases {
        assert_eq!(
            parsed(value, inline(base)),
            format!("ValueError: invalid literal for int() with base {base}: {quoted}\n"),
            "{value:?}"
        );
    }
    let surrogate = Str::of(&[0xED, 0xA0, 0x80], 1, false);
    let mut result = 0;
    assert!(typy_str_to_int(surrogate, inline(10), &mut result));
    assert_eq!(
        reported(),
        "ValueError: invalid literal for int() with base 10: '\\ud800'\n"
    );
    assert_eq!(live(), before);
}

#[test]
fn the_message_quotes_200_code_points_of_a_longer_repr() {
    let _state = serial();
    let start = "ValueError: invalid literal for int() with base 10: '";
    let message = parsed(&"x".repeat(300), inline(10));
    assert_eq!(message, format!("{start}{}\n", "x".repeat(199)));
    let message = parsed(&"\u{e9}".repeat(300), inline(10));
    assert_eq!(message, format!("{start}{}\n", "\u{e9}".repeat(199)));
}

#[test]
fn a_base_other_than_0_and_2_to_36_raises_value_error() {
    let _state = serial();
    let big = from_limbs(false, &[0, 1]);
    for base in [inline(1), inline(37), inline(-1), big] {
        assert_eq!(
            parsed("12", base),
            "ValueError: int() base must be >= 2 and <= 36, or 0\n"
        );
    }
    typy_int_release(big);
}

#[test]
fn more_than_4300_digits_in_a_base_not_a_power_of_two_raise_value_error() {
    let _state = serial();
    for (value, base, count) in [
        (format!("0{}", "1".repeat(5000)), 0, 5001),
        ("0".repeat(5000), 0, 5000),
        ("1".repeat(4301), 10, 4301),
    ] {
        assert_eq!(
            parsed(&value, inline(base)),
            format!(
                "ValueError: Exceeds the limit (4300 digits) for integer string conversion: \
                 value has {count} digits; use sys.set_int_max_str_digits() to increase the \
                 limit\n"
            )
        );
    }
}
