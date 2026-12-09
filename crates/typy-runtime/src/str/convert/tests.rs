use super::{typy_str_chr, typy_str_ord, typy_str_write};
use crate::alloc::live;
use crate::exception::tests::reported;
use crate::int::{from_limbs, inline, typy_int_release};
use crate::io::flush;
use crate::io::tests::written;
use crate::str::{Str, typy_str_release};
use crate::tests::serial;

/// Returns the `str` of the generalized UTF-8 `bytes`, of `characters` code points.
fn text(bytes: &[u8], characters: usize) -> Str {
    Str::of(bytes, characters, bytes.is_ascii())
}

#[test]
fn ord_gives_the_code_point_of_a_str_of_one_and_raises_for_another_length() {
    let _state = serial();
    for (value, code_point) in [
        (text(b"a", 1), 97),
        (text("\u{e9}".as_bytes(), 1), 0xE9),
        (text("\u{20ac}".as_bytes(), 1), 0x20AC),
        (text("\u{1f600}".as_bytes(), 1), 0x1_F600),
        (text(&[0xED, 0xA0, 0x80], 1), 0xD800),
    ] {
        let mut result = 0;
        assert!(!typy_str_ord(value, &mut result));
        assert_eq!(result, inline(code_point));
    }
    for (value, length) in [(text(b"ab", 2), 2), (text(b"", 0), 0)] {
        let mut result = 0;
        assert!(typy_str_ord(value, &mut result));
        assert_eq!(
            reported(),
            format!("TypeError: ord() expected a character, but string of length {length} found\n")
        );
    }
}

#[test]
fn chr_gives_the_str_of_a_code_point_and_raises_for_one_outside_unicode() {
    let _state = serial();
    let before = live();
    for (code_point, bytes) in [
        (65, "A".as_bytes()),
        (0xE9, "\u{e9}".as_bytes()),
        (0x20AC, "\u{20ac}".as_bytes()),
        (0x1_F600, "\u{1f600}".as_bytes()),
        (0xD800, &[0xED, 0xA0, 0x80]),
        (0x10_FFFF, "\u{10ffff}".as_bytes()),
    ] {
        let mut result = Str::of(b"", 0, true);
        assert!(!typy_str_chr(inline(code_point), &mut result));
        assert_eq!(result.bytes(), bytes, "{code_point:x}");
        assert_eq!(result.characters(), 1);
        typy_str_release(result);
    }
    let big = from_limbs(false, &[0, 1]);
    for code in [inline(-1), inline(0x11_0000), big] {
        let mut result = Str::of(b"", 0, true);
        assert!(typy_str_chr(code, &mut result));
        assert_eq!(reported(), "ValueError: chr() arg not in range(0x110000)\n");
    }
    typy_int_release(big);
    assert_eq!(live(), before);
}

#[test]
fn a_write_of_a_lone_surrogate_raises_unicode_encode_error_naming_its_position() {
    let _state = serial();
    flush();
    written();
    assert!(!typy_str_write(text("caf\u{e9}".as_bytes(), 4)));
    assert!(!typy_str_write(text(b"ok", 2)));
    // U+D7FF starts with the byte a surrogate starts with, and is no surrogate.
    assert!(!typy_str_write(text("\u{d7ff}".as_bytes(), 1)));
    flush();
    assert_eq!(written(), "caf\u{e9}ok\u{d7ff}".as_bytes());
    let mut bytes = "\u{e9}a".as_bytes().to_vec();
    bytes.extend([0xED, 0xBF, 0xBF]);
    assert!(typy_str_write(text(&bytes, 3)));
    assert_eq!(
        reported(),
        "UnicodeEncodeError: 'utf-8' codec can't encode character '\\udfff' in position 2: \
         surrogates not allowed\n"
    );
    flush();
    assert_eq!(written(), b"");
}
