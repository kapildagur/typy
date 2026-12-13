//! `int()` of a `str`, as CPython's `PyLong_FromUnicodeObject` reads it. Each code point
//! is first read as an ASCII byte: itself when ASCII, a space for Unicode white space,
//! and its ASCII digit for a Unicode decimal digit. Then come white space, a sign, the
//! base's prefix, digits with single underscores between them, and white space. A base
//! of 0 takes the base from the prefix, as a literal does.

#[cfg(test)]
mod tests;

use super::convert::{decode, sequence};
use super::repr::typy_str_repr;
use super::{Str, typy_str_release};
use crate::exception::{decimal, raise, raise_built};
use crate::int::{build, view};
use crate::unicode;

/// The most digits `int()` reads in a base that is not a power of two, as
/// `sys.get_int_max_str_digits()` gives by default.
const DIGIT_LIMIT: usize = 4300;

/// The code points of the text's `repr()` that the message of an invalid literal quotes,
/// as CPython's `%.200R` cuts it.
const QUOTED: usize = 200;

/// A place in a text, whose code points are read as the ASCII bytes CPython's
/// `_PyUnicode_TransformDecimalAndSpaceToASCII` makes of them, as `int()` and `float()`
/// read them.
#[derive(Clone, Copy)]
pub(super) struct Cursor<'text> {
    rest: &'text [u8],
}

impl<'text> Cursor<'text> {
    /// Returns the place at the start of `text`, generalized UTF-8.
    pub(super) fn new(text: &'text [u8]) -> Self {
        Self { rest: text }
    }

    /// Returns whether the place is the end of the text.
    pub(super) fn at_end(self) -> bool {
        self.rest.is_empty()
    }

    /// Returns the byte of the code point at the place, 0 at the end: the code point when
    /// it is ASCII, a space for white space, the digit of a decimal digit, and `?`, which
    /// no rule takes, for another. An ASCII byte, the common case, is read here, and is
    /// inlined into each loop that reads the digits.
    #[inline]
    pub(super) fn peek(self) -> u8 {
        match self.rest.first() {
            None => 0,
            Some(&lead) if lead < 0x80 => lead,
            Some(&lead) => self.beyond_ascii(lead),
        }
    }

    /// Returns the byte `peek` gives of the code point at the place, whose first byte
    /// `lead` is not ASCII.
    #[inline(never)]
    fn beyond_ascii(self, lead: u8) -> u8 {
        let code_point = decode(&self.rest[..sequence(lead)]);
        if unicode::space(code_point) {
            return b' ';
        }
        unicode::decimal(code_point).map_or(b'?', |value| b"0123456789"[value as usize])
    }

    /// Returns the byte of the code point after the one at the place, which is not the
    /// end.
    fn second(self) -> u8 {
        let mut next = self;
        next.advance();
        next.peek()
    }

    /// Moves past the code point at the place, which is not the end.
    pub(super) fn advance(&mut self) {
        self.rest = &self.rest[sequence(self.rest[0])..];
    }

    /// Moves past the white space at the place, as `Py_ISSPACE` finds it.
    fn skip_space(&mut self) {
        while matches!(self.peek(), b' ' | b'\t'..=b'\r') {
            self.advance();
        }
    }
}

/// The digits of a valid text: its sign, its base, where its digits start and how many
/// they are, and whether a nonzero value makes it invalid after all, as a leading `0`
/// does in base 0.
struct Digits<'text> {
    negative: bool,
    base: u32,
    start: Cursor<'text>,
    count: usize,
    only_zero: bool,
    zero: bool,
}

impl Digits<'_> {
    /// Returns the value of each digit in order, past the underscores between them.
    fn values(&self) -> impl Iterator<Item = u32> {
        let (mut cursor, base) = (self.start, self.base);
        core::iter::from_fn(move || {
            while cursor.peek() == b'_' {
                cursor.advance();
            }
            let value = digit(cursor.peek(), base).expect("the scan counted this digit");
            cursor.advance();
            Some(value)
        })
        .take(self.count)
    }
}

/// Returns the value of `byte` as a digit of `base`, as `_PyLong_DigitValue` gives it,
/// or `None` when it is not one.
fn digit(byte: u8, base: u32) -> Option<u32> {
    let value = match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'z' => byte - b'a' + 10,
        b'A'..=b'Z' => byte - b'A' + 10,
        _ => return None,
    };
    Some(u32::from(value)).filter(|&value| value < base)
}

/// Returns the digits of `text`, generalized UTF-8, in `base`, 0 for the base its
/// prefix gives, or `None` when CPython finds it invalid.
fn scan(text: &[u8], base: u32) -> Option<Digits<'_>> {
    let mut cursor = Cursor::new(text);
    cursor.skip_space();
    let negative = cursor.peek() == b'-';
    if matches!(cursor.peek(), b'+' | b'-') {
        cursor.advance();
    }
    let zero_first = cursor.peek() == b'0';
    let letter = if zero_first {
        cursor.second().to_ascii_lowercase()
    } else {
        0
    };
    let (base, only_zero) = match (base, zero_first, letter) {
        (0, true, b'x') => (16, false),
        (0, true, b'o') => (8, false),
        (0, true, b'b') => (2, false),
        (0, true, _) => (10, true),
        (0, false, _) => (10, false),
        _ => (base, false),
    };
    if matches!((base, letter), (16, b'x') | (8, b'o') | (2, b'b')) {
        cursor.advance();
        cursor.advance();
        if cursor.peek() == b'_' {
            cursor.advance();
        }
    }
    if cursor.peek() == b'_' {
        return None;
    }
    let start = cursor;
    let (mut count, mut previous, mut zero) = (0, 0, true);
    loop {
        let byte = cursor.peek();
        if byte == b'_' {
            if previous == b'_' {
                return None;
            }
        } else if let Some(value) = digit(byte, base) {
            count += 1;
            zero &= value == 0;
        } else {
            break;
        }
        previous = byte;
        cursor.advance();
    }
    cursor.skip_space();
    if previous == b'_' || count == 0 || !cursor.at_end() {
        return None;
    }
    Some(Digits {
        negative,
        base,
        start,
        count,
        only_zero,
        zero,
    })
}

/// Sets `limbs` to `limbs * factor + addend`, which they have room for.
fn multiply_add(limbs: &mut [u64], factor: u64, addend: u64) {
    let mut carry = addend;
    for limb in limbs {
        let product = u128::from(*limb) * u128::from(factor) + u128::from(carry);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the low half of the product stays and the high half carries"
        )]
        {
            *limb = product as u64;
            carry = (product >> 64) as u64;
        }
    }
}

/// Returns the `int` word of `digits`. In a base that is a power of two each digit's
/// bits go to their place, in time linear in the digits; in another, the limbs are
/// multiplied by the base to the power of as many digits as a word holds, and those
/// digits added, as CPython's quadratic algorithm does.
fn value(digits: &Digits<'_>) -> u64 {
    let base = digits.base;
    if base.is_power_of_two() {
        let width = base.trailing_zeros() as usize;
        let capacity = (digits.count * width).div_ceil(64);
        return build(capacity, digits.negative, &|limbs| {
            let mut offset = digits.count * width;
            for value in digits.values() {
                offset -= width;
                let (limb, shift) = (offset / 64, offset % 64);
                limbs[limb] |= u64::from(value) << shift;
                if shift + width > 64 {
                    limbs[limb + 1] |= u64::from(value) >> (64 - shift);
                }
            }
        });
    }
    // Each digit takes at most as many bits as the base less one has, so the limbs hold
    // the value.
    let width = (base - 1).bit_width() as usize;
    let capacity = (digits.count * width).div_ceil(64);
    let base = u64::from(base);
    build(capacity, digits.negative, &|limbs| {
        let (mut chunk, mut scale) = (0_u64, 1_u64);
        for value in digits.values() {
            if scale > u64::MAX / base {
                multiply_add(limbs, scale, chunk);
                (chunk, scale) = (0, 1);
            }
            chunk = chunk * base + u64::from(value);
            scale *= base;
        }
        multiply_add(limbs, scale, chunk);
    })
}

/// Raises CPython's `ValueError` for `text`, an invalid literal in `base`, quoting the
/// first 200 code points of its `repr()`.
fn invalid(text: Str, base: u32) {
    let quoted = typy_str_repr(text);
    let bytes = quoted.bytes();
    let cut = bytes
        .iter()
        .enumerate()
        .filter(|&(_, &byte)| byte & 0xC0 != 0x80)
        .nth(QUOTED)
        .map_or(bytes.len(), |(index, _)| index);
    let mut digits = [0_u8; 20];
    let base = decimal(u64::from(base), &mut digits);
    let start = b"invalid literal for int() with base ".as_slice();
    raise_built(b"ValueError", &[start, base, b": ", &bytes[..cut]]);
    typy_str_release(quoted);
}

/// Gives, in `result`, `int(text, base)`, a new reference the caller owns, and returns
/// whether it raised `ValueError` instead: for a base other than 0 and 2 to 36, for a
/// text CPython does not read as an `int` in the base, or for more than 4,300 digits in
/// a base that is not a power of two.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_to_int(text: Str, base: u64, result: &mut u64) -> bool {
    let given = view(&base);
    let base = match given.magnitude.limbs() {
        &[value] if !given.negative && (value == 0 || (2..=36).contains(&value)) => {
            u32::try_from(value).expect("a base of 36 or less")
        }
        _ => {
            raise(b"ValueError", b"int() base must be >= 2 and <= 36, or 0");
            return true;
        }
    };
    let Some(digits) = scan(text.bytes(), base) else {
        invalid(text, base);
        return true;
    };
    if !digits.base.is_power_of_two() && digits.count > DIGIT_LIMIT {
        let mut figures = [0_u8; 20];
        let count = decimal(digits.count as u64, &mut figures);
        raise_built(
            b"ValueError",
            &[
                b"Exceeds the limit (4300 digits) for integer string conversion: value has ",
                count,
                b" digits; use sys.set_int_max_str_digits() to increase the limit",
            ],
        );
        return true;
    }
    if digits.only_zero && !digits.zero {
        invalid(text, base);
        return true;
    }
    *result = value(&digits);
    false
}
