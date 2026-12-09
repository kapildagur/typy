mod cpython;

use super::typy_str_repr;
use crate::alloc::live;
use crate::str::convert::encode;
use crate::str::{Str, typy_str_release};
use crate::tests::serial;

/// The FNV-1a hash's start and prime, 64 bits.
const FNV: (u64, u64) = (0xCBF2_9CE4_8422_2325, 0x100_0000_01B3);

/// Returns the `str` of the generalized UTF-8 `bytes`.
fn text(bytes: &[u8]) -> Str {
    let characters = bytes.iter().filter(|&&byte| byte & 0xC0 != 0x80).count();
    Str::of(bytes, characters, bytes.is_ascii())
}

#[test]
fn repr_writes_a_str_between_quotes_with_cpythons_escapes() {
    let _state = serial();
    let before = live();
    let cases: [(&[u8], &[u8], usize); 16] = [
        (b"", b"''", 2),
        (b"abc", b"'abc'", 5),
        (b"it's", b"\"it's\"", 6),
        (b"say \"hi\"", b"'say \"hi\"'", 10),
        (b"it's \"x\"", b"'it\\'s \"x\"'", 11),
        (b"a\\b", b"'a\\\\b'", 6),
        (b"\t\n\r", b"'\\t\\n\\r'", 8),
        (b"\x00\x1f\x7f", b"'\\x00\\x1f\\x7f'", 14),
        (b"caf\xc3\xa9", b"'caf\xc3\xa9'", 6),
        (b"\xc2\xa0\xc2\xad", b"'\\xa0\\xad'", 10),
        (b"\xe2\x80\xa8", b"'\\u2028'", 8),
        (b"\xed\xa0\x80", b"'\\ud800'", 8),
        (b"\xf0\x9f\x98\x80", b"'\xf0\x9f\x98\x80'", 3),
        (
            b"\xf3\xa0\x87\xb0\xf4\x8f\xbf\xbf",
            b"'\\U000e01f0\\U0010ffff'",
            22,
        ),
        (b"xxxxxxxxxxxxxxxxxxxx", b"'xxxxxxxxxxxxxxxxxxxx'", 22),
        (b"\xc2\x80\xc3\xbf\xc4\x80", b"'\\x80\xc3\xbf\xc4\x80'", 8),
    ];
    for (value, expected, characters) in cases {
        let value = text(value);
        let repr = typy_str_repr(value);
        assert_eq!(repr.bytes(), expected, "{:?}", value.bytes());
        assert_eq!(repr.characters(), characters, "{:?}", value.bytes());
        assert_eq!(repr.is_ascii(), expected.is_ascii(), "{:?}", value.bytes());
        typy_str_release(repr);
        typy_str_release(value);
    }
    assert_eq!(live(), before);
}

#[test]
fn repr_of_each_code_point_is_cpythons() {
    let _state = serial();
    let before = live();
    for (plane, &expected) in (0_u32..).zip(&cpython::PLANES) {
        let mut checksum = FNV.0;
        for code_point in plane << 16..(plane + 1) << 16 {
            let mut bytes = [0_u8; 4];
            let value = Str::of(encode(code_point, &mut bytes), 1, code_point < 0x80);
            let repr = typy_str_repr(value);
            for &byte in repr.bytes().iter().chain(&[0]) {
                checksum = (checksum ^ u64::from(byte)).wrapping_mul(FNV.1);
            }
            typy_str_release(repr);
        }
        assert_eq!(checksum, expected, "plane {plane}");
    }
    assert_eq!(live(), before);
}
