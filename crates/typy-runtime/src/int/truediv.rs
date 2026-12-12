//! `int / int`, as CPython's `long_true_divide` gives it: the double nearest the exact
//! quotient, a tie to the even one. Two magnitudes of 53 bits or fewer are exact doubles,
//! whose quotient the hardware rounds correctly. Otherwise the dividend, shifted so the
//! quotient keeps two or three bits past those of a double, or fewer below the smallest
//! normal double, is divided by the divisor; those bits, with whether anything was left
//! over, round it to even, and the result is scaled by the shift, exactly.

#[cfg(test)]
mod tests;

use super::divide::{divide, shifted_left};
use super::scratch::with;
use super::view;
use crate::exception::raise;

/// The bits of a double's mantissa, its leading one included, as C's `DBL_MANT_DIG`.
const MANTISSA_BITS: i64 = 53;

/// The smallest and the largest binary exponent of a normal double, as C's `DBL_MIN_EXP`
/// and `DBL_MAX_EXP` count them.
const MIN_EXPONENT: i64 = -1021;
const MAX_EXPONENT: i64 = 1024;

/// Gives, in `result`, `left / right` of two `int` words, and returns whether it raised
/// instead: `ZeroDivisionError: division by zero` for a divisor of zero, and
/// `OverflowError: integer division result too large for a float` past the largest
/// double.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_truediv(left: u64, right: u64, result: &mut f64) -> bool {
    let (dividend, divisor) = (view(&left), view(&right));
    let (a, b) = (
        trimmed(dividend.magnitude.limbs()),
        trimmed(divisor.magnitude.limbs()),
    );
    if b.is_empty() {
        raise(b"ZeroDivisionError", b"division by zero");
        return true;
    }
    let Some(magnitude) = quotient(a, b) else {
        raise(
            b"OverflowError",
            b"integer division result too large for a float",
        );
        return true;
    };
    *result = if dividend.negative == divisor.negative {
        magnitude
    } else {
        -magnitude
    };
    false
}

/// Returns `limbs` without the zero limbs at their top.
fn trimmed(limbs: &[u64]) -> &[u64] {
    let used = limbs
        .iter()
        .rposition(|&limb| limb != 0)
        .map_or(0, |top| top + 1);
    &limbs[..used]
}

/// Returns the bit length of the trimmed magnitude `limbs`.
fn bit_length(limbs: &[u64]) -> i64 {
    limbs.last().map_or(0, |&top| {
        let length = i64::try_from(limbs.len()).expect("fewer than 2^63 limbs");
        (length - 1) * 64 + i64::from(64 - top.leading_zeros())
    })
}

/// Returns the double nearest `a / b` of two trimmed magnitudes, `b` not zero, or `None`
/// past the largest double.
#[allow(
    clippy::cast_precision_loss,
    reason = "each conversion is of a value a double holds exactly"
)]
fn quotient(a: &[u64], b: &[u64]) -> Option<f64> {
    let (a_bits, b_bits) = (bit_length(a), bit_length(b));
    if a_bits == 0 {
        return Some(0.0);
    }
    if a_bits <= MANTISSA_BITS && b_bits <= MANTISSA_BITS {
        return Some(a[0] as f64 / b[0] as f64);
    }
    let difference = a_bits - b_bits;
    if difference > MAX_EXPONENT {
        return None;
    }
    if difference < MIN_EXPONENT - MANTISSA_BITS - 1 {
        return Some(0.0);
    }
    let shift = difference.max(MIN_EXPONENT) - MANTISSA_BITS - 2;
    let (x, inexact) = scaled_quotient(a, b, shift);
    let x_bits = i64::from(64 - x.leading_zeros());
    let extra_bits = x_bits.max(MIN_EXPONENT - shift) - MANTISSA_BITS;
    let mask = 1_u64 << (extra_bits - 1);
    let mut low = x | u64::from(inexact);
    if low & mask != 0 && low & (3 * mask - 1) != 0 {
        low += mask;
    }
    let whole = low & !(2 * mask - 1);
    let carried = whole == 1 << x_bits;
    let rounded = whole as f64;
    if shift + x_bits > MAX_EXPONENT || (shift + x_bits == MAX_EXPONENT && carried) {
        return None;
    }
    Some(scaled(rounded, shift))
}

/// Returns `floor(a * 2^-shift / b)`, which fits a word, and whether the division left
/// anything over: the dividend shifted left for a shift of zero or less, else right,
/// dropping bits that also count as left over.
fn scaled_quotient(a: &[u64], b: &[u64], shift: i64) -> (u64, bool) {
    let left = usize::try_from(-shift.min(0)).expect("a shift left of at most 1076 bits");
    let right = usize::try_from(shift.max(0)).expect("a shift right below 2^63 bits");
    let length = (a.len() + left / 64 + 1).max(b.len());
    with(2 * length, |work| {
        let (numerator, quotient) = work.split_at_mut(length);
        let mut dropped = false;
        if right == 0 {
            let bits = u32::try_from(left % 64).expect("below 64");
            shifted_left(a, bits, &mut numerator[left / 64..]);
        } else {
            let (limb, bits) = (right / 64, right % 64);
            dropped = a[..limb].iter().any(|&low| low != 0) || a[limb] & ((1 << bits) - 1) != 0;
            for (index, slot) in numerator.iter_mut().enumerate() {
                let low = a.get(limb + index).copied().unwrap_or(0) >> bits;
                let high = match bits {
                    0 => 0,
                    _ => a.get(limb + index + 1).copied().unwrap_or(0) << (64 - bits),
                };
                *slot = low | high;
            }
        }
        let remainder = divide(numerator, b, quotient, None);
        (quotient[0], dropped || remainder)
    })
}

/// Returns 2^`power`, for a power the double holds, from -1022 to 1023.
fn power_of_two(power: i64) -> f64 {
    let biased = u64::try_from(power + 1023).expect("a normal power of two");
    f64::from_bits(biased << 52)
}

/// Returns `value`, a whole number of a double, times 2^`power`, which the rounding made
/// exactly a double: in two steps below 2^-1022, the first keeping the value normal.
fn scaled(value: f64, power: i64) -> f64 {
    if power < -1022 {
        return value * power_of_two(-1022) * power_of_two(power + 1022);
    }
    value * power_of_two(power)
}
