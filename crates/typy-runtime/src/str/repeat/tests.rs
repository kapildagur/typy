use super::typy_str_repeat;
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::str::{Str, typy_str_release};
use crate::tests::serial;

/// Returns the `str` of the text `text`.
fn text(text: &str) -> Str {
    Str::of(text.as_bytes(), text.chars().count(), text.is_ascii())
}

/// Returns the text of `text * count`, or of the exception it raised, releasing every
/// value it makes.
fn repeated(text: Str, count: u64) -> String {
    let mut result = Str::of(b"", 0, true);
    if typy_str_repeat(text, count, &mut result) {
        return reported();
    }
    let written = String::from_utf8(result.bytes().to_vec()).expect("UTF-8");
    assert_eq!(result.characters(), written.chars().count());
    typy_str_release(result);
    written
}

#[test]
fn a_text_repeats_its_count_of_times_and_none_for_a_count_of_zero_or_less() {
    let _state = serial();
    let before = live();
    let short = text("ab");
    let accented = text("\u{e9}t\u{e9}");
    for (value, count, expected) in [
        (short, 3, "ababab"),
        (short, 0, ""),
        (short, -2, ""),
        (short, 1, "ab"),
        (short, 8, "abababababababab"),
        (
            accented,
            4,
            "\u{e9}t\u{e9}\u{e9}t\u{e9}\u{e9}t\u{e9}\u{e9}t\u{e9}",
        ),
        (text(""), 1 << 40, ""),
        (accented, 2, "\u{e9}t\u{e9}\u{e9}t\u{e9}"),
    ] {
        assert_eq!(repeated(value, inline(count)), expected, "{expected}");
    }
    let long = "ab".repeat(40);
    assert_eq!(repeated(short, inline(40)), long);
    typy_str_release(accented);
    assert_eq!(live(), before);
}

#[test]
fn a_count_beyond_a_word_or_a_result_beyond_memory_raises() {
    let _state = serial();
    let before = live();
    let short = text("ab");
    let at_least = |negative: bool, limbs: &[u64]| from_limbs(negative, limbs);
    let cases = [
        (
            short,
            at_least(false, &[0, 1]),
            "OverflowError: cannot fit 'int' into an index-sized integer\n",
        ),
        (
            short,
            at_least(true, &[0, 1]),
            "OverflowError: cannot fit 'int' into an index-sized integer\n",
        ),
        (
            short,
            at_least(false, &[1 << 63]),
            "OverflowError: cannot fit 'int' into an index-sized integer\n",
        ),
        (
            short,
            at_least(false, &[(1 << 63) - 1]),
            "OverflowError: repeated string is too long\n",
        ),
        (
            text("a"),
            at_least(false, &[(1 << 63) - 1]),
            "MemoryError\n",
        ),
    ];
    for (value, count, expected) in cases {
        assert_eq!(repeated(value, count), expected);
        typy_int_release(count);
    }
    // -2^63 still fits a word, so it repeats as any negative count does.
    let lowest = at_least(true, &[1 << 63]);
    assert_eq!(repeated(short, lowest), "");
    typy_int_release(lowest);
    assert_eq!(live(), before);
}
