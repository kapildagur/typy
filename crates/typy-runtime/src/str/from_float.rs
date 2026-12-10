//! The text of a `float`, as `repr()` and `str()` write it: the shortest digits Ryu gives
//! (ADR-0053), laid out as CPython's `format_float_short` lays them out in mode `'r'`.
//! The digits take an exponent when the decimal point falls 16 places or more after the
//! first, or four or more before it, written with its sign and at least two digits, as
//! `1e+16` or `1.5e-05`; otherwise they stand around the point, with `.0` after a whole
//! number. The text of an infinity is `inf` or `-inf`, and of a NaN `nan`.

#[cfg(test)]
mod tests;

use super::Str;
use crate::float::shortest;

/// The most bytes the text of a double takes: a sign, 17 digits, a point and `e-308`.
const LONGEST: usize = 32;

/// Returns the `str` of the `float` `value`.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_from_float(value: f64) -> Str {
    let mut text = [0_u8; LONGEST];
    let length = written(value, &mut text);
    Str::from_ascii(&text[..length])
}

/// Writes the text of `value` to `text` and returns its length.
fn written(value: f64, text: &mut [u8; LONGEST]) -> usize {
    if value.is_nan() {
        text[..3].copy_from_slice(b"nan");
        return 3;
    }
    let mut at = 0;
    let mut put = |bytes: &[u8]| {
        text[at..at + bytes.len()].copy_from_slice(bytes);
        at += bytes.len();
    };
    if value.is_sign_negative() {
        put(b"-");
    }
    if value.is_infinite() {
        put(b"inf");
        return at;
    }
    let decimal = shortest(value);
    let mut buffer = [0_u8; 20];
    let digits = decimal_digits(decimal.digits, &mut buffer);
    let count = i32::try_from(digits.len()).expect("17 digits or fewer");
    let point = count + decimal.exponent;
    let zeros = [b'0'; 20];
    if point <= -4 || point > 16 {
        put(&digits[..1]);
        if digits.len() > 1 {
            put(b".");
            put(&digits[1..]);
        }
        let exponent = point - 1;
        put(if exponent < 0 { b"e-" } else { b"e+" });
        let mut figures = [0_u8; 20];
        let magnitude = decimal_digits(u64::from(exponent.unsigned_abs()), &mut figures);
        if magnitude.len() < 2 {
            put(b"0");
        }
        put(magnitude);
    } else if point <= 0 {
        put(b"0.");
        put(&zeros[..point.unsigned_abs() as usize]);
        put(digits);
    } else if point < count {
        let whole = point.unsigned_abs() as usize;
        put(&digits[..whole]);
        put(b".");
        put(&digits[whole..]);
    } else {
        put(digits);
        put(&zeros[..(point - count).unsigned_abs() as usize]);
        put(b".0");
    }
    at
}

/// Writes `value` in decimal at the end of `buffer` and returns the digits.
fn decimal_digits(mut value: u64, buffer: &mut [u8; 20]) -> &[u8] {
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = b"0123456789"[(value % 10) as usize];
        value /= 10;
        if value == 0 {
            return &buffer[start..];
        }
    }
}
