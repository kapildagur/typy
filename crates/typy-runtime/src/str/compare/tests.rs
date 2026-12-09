use super::typy_str_compare;
use crate::str::Str;

/// Returns the `str` of the generalized UTF-8 `bytes`, of `characters` code points.
fn text(bytes: &[u8], characters: usize) -> Str {
    Str::of(bytes, characters, bytes.is_ascii())
}

#[test]
fn texts_order_by_their_code_points_surrogates_included() {
    let surrogate = [0xED, 0xA0, 0x80];
    let private = [0xEE, 0x80, 0x80];
    let emoji = "\u{1f600}".as_bytes();
    for (left, right, order) in [
        (text(b"a", 1), text(b"b", 1), -1),
        (text(b"b", 1), text(b"a", 1), 1),
        (text(b"ab", 2), text(b"ab", 2), 0),
        (text(b"ab", 2), text(b"abc", 3), -1),
        (text(&surrogate, 1), text(&private, 1), -1),
        (text(&private, 1), text(emoji, 1), -1),
    ] {
        assert_eq!(typy_str_compare(left, right), order);
    }
}
