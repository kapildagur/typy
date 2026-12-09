use super::typy_str_getitem;
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::str::{Str, typy_str_release};
use crate::tests::serial;

/// Returns the `str` of the text `text`.
fn text(text: &str) -> Str {
    Str::of(text.as_bytes(), text.chars().count(), text.is_ascii())
}

/// Returns the text of `value[index]`, or of the exception it raised.
fn item(value: Str, index: u64) -> String {
    let mut result = Str::of(b"", 0, true);
    if typy_str_getitem(value, index, &mut result) {
        return reported();
    }
    assert_eq!(result.characters(), 1);
    let written = String::from_utf8(result.bytes().to_vec()).expect("UTF-8");
    assert_eq!(result.is_ascii(), written.is_ascii());
    typy_str_release(result);
    written
}

#[test]
fn an_index_finds_its_code_point_from_the_start_or_from_the_end() {
    let _state = serial();
    let before = live();
    let ascii = text("a text of more than fifteen bytes");
    let accented = text("caf\u{e9} \u{1f600}!");
    for (value, index, expected) in [
        (ascii, 0, "a"),
        (ascii, 7, "o"),
        (ascii, -1, "s"),
        (ascii, -33, "a"),
        (accented, 3, "\u{e9}"),
        (accented, 5, "\u{1f600}"),
        (accented, -1, "!"),
        (accented, 0, "c"),
    ] {
        assert_eq!(item(value, inline(index)), expected, "{index}");
    }
    for value in [ascii, accented] {
        typy_str_release(value);
    }
    assert_eq!(live(), before);
}

#[test]
fn an_index_outside_the_text_or_beyond_a_word_raises_index_error() {
    let _state = serial();
    let before = live();
    let short = text("ab");
    for index in [inline(2), inline(-3)] {
        assert_eq!(
            item(short, index),
            "IndexError: string index out of range\n"
        );
    }
    assert_eq!(item(text(""), 0), "IndexError: string index out of range\n");
    // -2^63 fits a signed word, so it is an index out of range, not beyond a word.
    let lowest = from_limbs(true, &[1 << 63]);
    assert_eq!(
        item(short, lowest),
        "IndexError: string index out of range\n"
    );
    typy_int_release(lowest);
    for index in [
        from_limbs(false, &[0, 1]),
        from_limbs(true, &[0, 1]),
        from_limbs(false, &[1 << 63]),
        from_limbs(true, &[(1 << 63) + 1]),
    ] {
        assert_eq!(
            item(short, index),
            "IndexError: cannot fit 'int' into an index-sized integer\n"
        );
        typy_int_release(index);
    }
    assert_eq!(live(), before);
}
