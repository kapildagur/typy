use super::typy_str_concat;
use crate::alloc::live;
use crate::str::{Str, typy_str_release};
use crate::tests::serial;

/// Returns the `str` of the text `text`.
fn text(text: &str) -> Str {
    Str::of(text.as_bytes(), text.chars().count(), text.is_ascii())
}

#[test]
fn two_texts_join_inline_or_on_the_heap_counting_their_code_points() {
    let _state = serial();
    let before = live();
    for (left, right, joined, inline) in [
        ("ab", "cd", "abcd", true),
        ("caf", "\u{e9}", "caf\u{e9}", true),
        ("\u{e9}t\u{e9}", " d", "\u{e9}t\u{e9} d", true),
        ("eight by", "tes more", "eight bytes more", false),
        (
            "a long text on the heap ",
            "and \u{e9} more",
            "a long text on the heap and \u{e9} more",
            false,
        ),
    ] {
        let (a, b) = (text(left), text(right));
        let result = typy_str_concat(a, b);
        assert_eq!(result.bytes(), joined.as_bytes());
        assert_eq!(result.is_inline(), inline, "{joined}");
        assert_eq!(result.characters(), joined.chars().count(), "{joined}");
        assert_eq!(result.is_ascii(), joined.is_ascii(), "{joined}");
        for value in [a, b, result] {
            typy_str_release(value);
        }
    }
    assert_eq!(live(), before);
}

#[test]
fn joining_an_empty_text_gives_the_other_itself_with_a_new_reference() {
    let _state = serial();
    let before = live();
    let long = text("a text of more than fifteen bytes");
    let empty = text("");
    for result in [typy_str_concat(long, empty), typy_str_concat(empty, long)] {
        assert_eq!(result, long);
        typy_str_release(result);
    }
    assert_eq!(live(), before + 1);
    typy_str_release(long);
    assert_eq!(live(), before);
}
