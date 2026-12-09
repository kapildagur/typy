//! `ord` and `chr`: the code point of a `str` of one, and the `str` of one code point,
//! with CPython's errors; and the write of a `str` to standard output, which refuses a
//! lone surrogate with `UnicodeEncodeError`, as CPython's UTF-8 codec does.

#[cfg(test)]
mod tests;

use super::Str;
use crate::exception::{decimal, raise, raise_built};
use crate::int::{inline, view};
use crate::io;

/// The code points of Python, U+0000 to U+10FFFF.
const CODE_POINTS: u64 = 0x11_0000;

/// Gives, in `result`, `ord(text)`, the code point of a `str` of one as an `int` word,
/// and returns whether it raised `TypeError` instead, for a `str` of another length.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_ord(text: Str, result: &mut u64) -> bool {
    let characters = text.characters();
    if characters != 1 {
        let mut digits = [0_u8; 20];
        let length = decimal(characters as u64, &mut digits);
        let expected = b"ord() expected a character, but string of length ".as_slice();
        raise_built(b"TypeError", &[expected, length, b" found"]);
        return true;
    }
    let code_point = decode(text.bytes());
    *result = inline(i64::from(code_point));
    false
}

/// Gives, in `result`, `chr(code)`, the `str` of the code point the `int` word `code`
/// names, and returns whether it raised `ValueError` instead, for one outside
/// U+0000 to U+10FFFF.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_chr(code: u64, result: &mut Str) -> bool {
    let code = view(&code);
    let code_point = match code.magnitude.limbs() {
        &[value] if !code.negative && value < CODE_POINTS => u32::try_from(value).ok(),
        _ => None,
    };
    let Some(code_point) = code_point else {
        raise(b"ValueError", b"chr() arg not in range(0x110000)");
        return true;
    };
    let mut bytes = [0_u8; 4];
    let encoded = encode(code_point, &mut bytes);
    *result = Str::of(encoded, 1, code_point < 0x80);
    false
}

/// Writes the `str` `text` to standard output, and returns whether it raised
/// `UnicodeEncodeError` instead, for a text that holds a lone surrogate, which UTF-8
/// cannot write; then none of the text is written, as CPython encodes a text whole
/// before it writes it.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_write(text: Str) -> bool {
    let bytes = text.bytes();
    let surrogate = if text.is_ascii() {
        None
    } else {
        surrogate(bytes)
    };
    let Some((start, position)) = surrogate else {
        io::write(bytes);
        return false;
    };
    let code_point = decode(&bytes[start..start + 3]);
    let mut code = [0_u8; 4];
    let hex = hexadecimal(code_point, &mut code);
    let mut digits = [0_u8; 20];
    let position = decimal(position as u64, &mut digits);
    raise_built(
        b"UnicodeEncodeError",
        &[
            b"'utf-8' codec can't encode character '\\u",
            hex,
            b"' in position ",
            position,
            b": surrogates not allowed",
        ],
    );
    true
}

/// Returns the byte at which the first lone surrogate of `bytes`, generalized UTF-8,
/// starts, and its index among the code points, or `None` when it holds none.
fn surrogate(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut position = 0;
    for (start, window) in bytes.windows(2).enumerate() {
        if window[0] == 0xED && window[1] >= 0xA0 {
            return Some((start, position));
        }
        if window[0] & 0xC0 != 0x80 {
            position += 1;
        }
    }
    None
}

/// Writes the low bits of `value` to `digits`, one lowercase hexadecimal digit to each
/// byte, as CPython writes an escape, and returns them.
pub(super) fn hexadecimal(value: u32, digits: &mut [u8]) -> &[u8] {
    let count = digits.len();
    for (index, digit) in digits.iter_mut().enumerate() {
        let shift = 4 * (count - 1 - index);
        *digit = b"0123456789abcdef"[((value >> shift) & 0xF) as usize];
    }
    digits
}

/// Returns the number of bytes of the code point whose generalized UTF-8 starts with
/// the byte `lead`.
pub(super) const fn sequence(lead: u8) -> usize {
    match lead {
        0..=0x7F => 1,
        0x80..=0xDF => 2,
        0xE0..=0xEF => 3,
        _ => 4,
    }
}

/// Returns the code point of `bytes`, one code point in generalized UTF-8.
pub(super) fn decode(bytes: &[u8]) -> u32 {
    let (&lead, rest) = bytes.split_first().expect("a code point has a byte");
    let bits = match rest.len() {
        0 => u32::from(lead),
        1 => u32::from(lead & 0x1F),
        2 => u32::from(lead & 0x0F),
        _ => u32::from(lead & 0x07),
    };
    rest.iter().fold(bits, |code_point, &byte| {
        (code_point << 6) | u32::from(byte & 0x3F)
    })
}

/// Writes `code_point` in generalized UTF-8 to `bytes`, a surrogate as three bytes of its
/// own, and returns the bytes written.
pub(super) fn encode(code_point: u32, bytes: &mut [u8; 4]) -> &[u8] {
    let continuation = |shift: u32| 0x80 | ((code_point >> shift) & 0x3F) as u8;
    #[allow(
        clippy::cast_possible_truncation,
        reason = "each lead byte holds the bits of the code point its length leaves"
    )]
    let length = match code_point {
        0..=0x7F => {
            bytes[0] = code_point as u8;
            1
        }
        0x80..=0x7FF => {
            bytes[..2].copy_from_slice(&[0xC0 | (code_point >> 6) as u8, continuation(0)]);
            2
        }
        0x800..=0xFFFF => {
            let lead = 0xE0 | (code_point >> 12) as u8;
            bytes[..3].copy_from_slice(&[lead, continuation(6), continuation(0)]);
            3
        }
        _ => {
            let lead = 0xF0 | (code_point >> 18) as u8;
            bytes.copy_from_slice(&[lead, continuation(12), continuation(6), continuation(0)]);
            4
        }
    };
    &bytes[..length]
}
