//! Integers of any size, held in the layout of the runtime (ADR-0021).

#[cfg(test)]
mod tests;

use std::cmp::Ordering;
use std::fmt;

/// The runtime holds an `int` below 2^63 inline, without a heap object.
const INLINE_LIMIT: u64 = 1 << 63;

/// The largest power of ten below 2^64, and its number of zeros.
const DECIMAL_CHUNK: u64 = 10_000_000_000_000_000_000;
const DECIMAL_CHUNK_DIGITS: usize = 19;

/// A non-negative integer of any size: below 2^63 inline, any other value as 64-bit limbs,
/// least significant first, the last one not zero.
///
/// Each value has one form, so two integers are equal exactly when their forms are.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Integer(Form);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Form {
    Inline(u64),
    Limbs(Box<[u64]>),
}

impl Integer {
    /// Returns the limbs of the value, least significant first; a value held inline,
    /// zero included, is one limb.
    #[must_use]
    pub fn limbs(&self) -> &[u64] {
        match &self.0 {
            Form::Inline(value) => std::slice::from_ref(value),
            Form::Limbs(limbs) => limbs,
        }
    }

    /// Returns whether the value is below 2^63, which the runtime holds inline.
    #[must_use]
    pub const fn is_inline(&self) -> bool {
        matches!(self.0, Form::Inline(_))
    }

    /// Returns the value, or `None` when it needs more than 64 bits.
    #[must_use]
    pub fn to_u64(&self) -> Option<u64> {
        match self.limbs() {
            [value] => Some(*value),
            _ => None,
        }
    }

    /// Reads the digits of a radix of 2, 8, 10 or 16, without underscores or a prefix.
    ///
    /// A character that is no digit of the radix counts as 0, so no text makes it fail.
    pub(crate) fn from_digits(digits: &str, radix: u32) -> Self {
        let limbs = if radix == 10 {
            decimal_limbs(digits)
        } else {
            binary_limbs(digits, radix)
        };
        Self::from_limbs(limbs)
    }

    fn from_limbs(mut limbs: Vec<u64>) -> Self {
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        match limbs.as_slice() {
            [] => Self(Form::Inline(0)),
            [value] if *value < INLINE_LIMIT => Self(Form::Inline(*value)),
            _ => Self(Form::Limbs(limbs.into_boxed_slice())),
        }
    }
}

impl From<u64> for Integer {
    fn from(value: u64) -> Self {
        Self::from_limbs(vec![value])
    }
}

impl Ord for Integer {
    fn cmp(&self, other: &Self) -> Ordering {
        let (left, right) = (self.limbs(), other.limbs());
        left.len()
            .cmp(&right.len())
            .then_with(|| left.iter().rev().cmp(right.iter().rev()))
    }
}

impl PartialOrd for Integer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Integer {
    /// Writes the value in decimal, as `str()` of a Python `int` does.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Form::Inline(value) = self.0 {
            return write!(formatter, "{value}");
        }
        let mut limbs = self.limbs().to_vec();
        let mut chunks = Vec::new();
        while !limbs.is_empty() {
            chunks.push(divide(&mut limbs, DECIMAL_CHUNK));
            while limbs.last() == Some(&0) {
                limbs.pop();
            }
        }
        // A value held in limbs gives at least one chunk; the first is written unpadded.
        let mut chunks = chunks.iter().rev();
        let first = chunks.next().unwrap_or(&0);
        let width = DECIMAL_CHUNK_DIGITS;
        write!(formatter, "{first}")
            .and_then(|()| chunks.try_for_each(|chunk| write!(formatter, "{chunk:0width$}")))
    }
}

/// Reads decimal digits in chunks of 19, each a step of multiplying by 10^19 and adding.
fn decimal_limbs(digits: &str) -> Vec<u64> {
    let mut limbs = Vec::new();
    let first = match digits.len() % DECIMAL_CHUNK_DIGITS {
        0 => DECIMAL_CHUNK_DIGITS,
        length => length,
    };
    let mut start = 0;
    let mut end = first.min(digits.len());
    while start < end {
        let chunk = &digits.as_bytes()[start..end];
        let value = chunk
            .iter()
            .fold(0, |value, &byte| value * 10 + digit(byte, 10));
        let multiplier = 10_u64.pow(u32::try_from(chunk.len()).unwrap_or(0));
        multiply_add(&mut limbs, multiplier, value);
        start = end;
        end = (end + DECIMAL_CHUNK_DIGITS).min(digits.len());
    }
    limbs
}

/// Packs the bits of binary, octal or hexadecimal digits, the last digit lowest.
fn binary_limbs(digits: &str, radix: u32) -> Vec<u64> {
    let bits = radix.trailing_zeros();
    let mut limbs = Vec::new();
    let mut pending: u128 = 0;
    let mut filled = 0;
    for &byte in digits.as_bytes().iter().rev() {
        pending |= u128::from(digit(byte, radix)) << filled;
        filled += bits;
        if filled >= 64 {
            limbs.push(low(pending));
            pending >>= 64;
            filled -= 64;
        }
    }
    limbs.push(low(pending));
    limbs
}

/// Sets `limbs` to `limbs * multiplier + addend`.
fn multiply_add(limbs: &mut Vec<u64>, multiplier: u64, addend: u64) {
    let mut carry = u128::from(addend);
    for limb in limbs.iter_mut() {
        let product = u128::from(*limb) * u128::from(multiplier) + carry;
        *limb = low(product);
        carry = product >> 64;
    }
    if carry != 0 {
        limbs.push(low(carry));
    }
}

/// Divides `limbs` by `divisor` in place and returns the remainder.
fn divide(limbs: &mut [u64], divisor: u64) -> u64 {
    let mut remainder: u128 = 0;
    for limb in limbs.iter_mut().rev() {
        let current = (remainder << 64) | u128::from(*limb);
        *limb = low(current / u128::from(divisor));
        remainder = current % u128::from(divisor);
    }
    low(remainder)
}

/// Returns the low 64 bits of `value`.
fn low(value: u128) -> u64 {
    u64::try_from(value & u128::from(u64::MAX)).unwrap_or(0)
}

/// Returns the value of an ASCII digit of `radix`, or 0 for any other byte.
fn digit(byte: u8, radix: u32) -> u64 {
    u64::from(char::from(byte).to_digit(radix).unwrap_or(0))
}
