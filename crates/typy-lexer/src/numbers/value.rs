//! The value of a numeric literal (LR 2.6, ADR-0021, ADR-0024).

#[cfg(test)]
mod tests;

use super::integer::Integer;
use crate::diagnostics::{Decoded, Diagnostic, DiagnosticKind, MAX_DECIMAL_DIGITS};
use crate::source::Span;

/// The value of a numeric literal.
#[derive(Debug, Clone, PartialEq)]
pub enum Number {
    /// An integer of any size, such as `0x_ff`.
    Integer(Integer),
    /// A floating-point number, such as `1.5e-3`, rounded as CPython rounds it.
    Float(f64),
    /// An imaginary number, such as `2j`, by the value of its imaginary part.
    Imaginary(f64),
}

/// Returns the value of the numeric literal `text`, which starts at offset `start` of its
/// source.
///
/// `text` is the text of a [`TokenKind::Number`](crate::TokenKind) token the lexer found no
/// error in. A decimal integer of more than 4300 digits is refused, as CPython refuses it
/// before the program runs (NUM-04), and its value is zero. Other text gives some value
/// and never a panic.
#[must_use]
pub fn decode_number(text: &str, start: u32) -> Decoded<Number> {
    let digits: String = text.chars().filter(|&character| character != '_').collect();
    if let Some(imaginary) = digits.strip_suffix(['j', 'J']) {
        return Decoded::new(Number::Imaginary(float(imaginary)), Vec::new());
    }
    let radix = match digits.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => 10,
    };
    if radix != 10 {
        let value = Integer::from_digits(&digits[2..], radix);
        return Decoded::new(Number::Integer(value), Vec::new());
    }
    if digits.contains(['.', 'e', 'E']) {
        return Decoded::new(Number::Float(float(&digits)), Vec::new());
    }
    let significant = digits.trim_start_matches('0');
    let count = saturating_u32(significant.len());
    if count > MAX_DECIMAL_DIGITS {
        let span = Span::new(start, start.saturating_add(saturating_u32(text.len())));
        let diagnostic = Diagnostic::new(DiagnosticKind::IntegerTooLong { digits: count }, span);
        return Decoded::new(Number::Integer(Integer::from(0)), vec![diagnostic]);
    }
    let value = Integer::from_digits(significant, 10);
    Decoded::new(Number::Integer(value), Vec::new())
}

/// Reads the digits of a float, which Rust rounds correctly, as CPython's
/// `PyOS_string_to_double` does; a value past the largest float is infinity in both.
fn float(digits: &str) -> f64 {
    digits.parse().unwrap_or(0.0)
}

/// Converts a length to `u32`, saturating, since `text` may come from outside a `Source`.
fn saturating_u32(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}
