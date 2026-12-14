//! An `int` and a `float` together, as CPython takes them: the `int` converted to the
//! nearest double, a tie to the even one, for arithmetic, which raises `OverflowError`
//! past the largest double; the two compared exactly, with no conversion, so
//! `2**53 + 1 == 2.0**53` is false and an `int` past the largest double still orders;
//! and `int()` of a `float`, its whole part, exactly.

#[cfg(test)]
mod tests;

use core::cmp::Ordering;

use super::compare::magnitudes;
use super::{from_limbs, view};
use crate::exception::raise;

/// The bits of a double's mantissa, its leading one included.
const MANTISSA_BITS: u32 = 53;

/// The order `typy_float_compare_int` gives a NaN, which no comparison but `!=` holds of.
const UNORDERED: i32 = 2;

/// Gives, in `result`, the `float` nearest the `int` `word`, and returns whether it raised
/// `OverflowError: int too large to convert to float` instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_float_from_int(word: u64, result: &mut f64) -> bool {
    let value = view(&word);
    let Some(magnitude) = nearest(value.magnitude.limbs()) else {
        raise(b"OverflowError", b"int too large to convert to float");
        return true;
    };
    *result = if value.negative {
        -magnitude
    } else {
        magnitude
    };
    false
}

/// Gives, in `result`, `int(value)` of a `float`, its whole part, cut toward zero, a new
/// reference the caller owns, and returns whether it raised instead: `OverflowError:
/// cannot convert float infinity to integer` for an infinity, and `ValueError: cannot
/// convert float NaN to integer` for a NaN.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_from_float(value: f64, result: &mut u64) -> bool {
    if value.is_nan() {
        raise(b"ValueError", b"cannot convert float NaN to integer");
        return true;
    }
    if value.is_infinite() {
        raise(
            b"OverflowError",
            b"cannot convert float infinity to integer",
        );
        return true;
    }
    *result = whole_part(value);
    false
}

/// Returns the `int` of the whole part of the finite `value`: its mantissa of 53 bits
/// shifted right for an exponent below 52, which drops the fraction, and left past it,
/// into at most 17 limbs, as the largest double has 1,024 bits.
fn whole_part(value: f64) -> u64 {
    let bits = value.to_bits();
    let negative = bits >> 63 == 1;
    let biased = i32::try_from(bits >> 52 & 0x7FF).expect("11 bits");
    if biased < 1023 {
        // Below one, and so a zero, a subnormal or a fraction.
        return 0;
    }
    let mantissa = bits & ((1 << 52) - 1) | 1 << 52;
    let shift = biased - 1075;
    if shift <= 0 {
        return from_limbs(negative, &[mantissa >> shift.unsigned_abs()]);
    }
    let shift = usize::try_from(shift).expect("a positive shift");
    let (limb, offset) = (shift / 64, shift % 64);
    let mut limbs = [0_u64; 17];
    limbs[limb] = mantissa << offset;
    if offset > 64 - MANTISSA_BITS as usize {
        limbs[limb + 1] = mantissa >> (64 - offset);
    }
    from_limbs(negative, &limbs)
}

/// Returns how the `float` `value` orders against the `int` `word`, exactly: -1 below
/// it, 0 equal, 1 above it, and 2 for a NaN, which orders against nothing.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_float_compare_int(value: f64, word: u64) -> i32 {
    if value.is_nan() {
        return UNORDERED;
    }
    if value.is_infinite() {
        return if value > 0.0 { 1 } else { -1 };
    }
    let int = view(&word);
    let limbs = int.magnitude.limbs();
    let int_sign = if magnitudes(limbs, &[]) == Ordering::Equal {
        0
    } else if int.negative {
        -1
    } else {
        1
    };
    let float_sign = if value == 0.0 {
        0
    } else if value < 0.0 {
        -1
    } else {
        1
    };
    if float_sign != int_sign || float_sign == 0 {
        return float_sign.cmp(&int_sign) as i32;
    }
    let magnitude = if float_sign < 0 { -value } else { value };
    let order = magnitude_order(magnitude, limbs) as i32;
    if float_sign < 0 { -order } else { order }
}

/// Returns the double nearest the magnitude `limbs`, a tie to the even one, or `None`
/// past the largest double. The 64 highest bits, with a last bit set when any bit below
/// them is, round as the exact magnitude does, as they hold 11 bits past the mantissa's.
fn nearest(limbs: &[u64]) -> Option<f64> {
    let bits = bit_length(limbs);
    if bits <= 64 {
        #[allow(
            clippy::cast_precision_loss,
            reason = "the conversion rounds to the nearest double, which is what is wanted"
        )]
        return Some(limbs.first().copied().unwrap_or(0) as f64);
    }
    if bits > 1024 {
        return None;
    }
    let shift = bits - 64;
    let (limb, offset) = (shift / 64, shift % 64);
    let mut window = limbs[limb] >> offset;
    if offset > 0 {
        window |= limbs[limb + 1] << (64 - offset);
    }
    let below = limbs[limb] & ((1 << offset) - 1) != 0 || limbs[..limb].iter().any(|&low| low != 0);
    #[allow(
        clippy::cast_precision_loss,
        reason = "the conversion rounds to the nearest double, which is what is wanted"
    )]
    let rounded = (window | u64::from(below)) as f64;
    let scale = f64::from_bits((shift as u64 + 1023) << 52);
    Some(rounded * scale).filter(|value| value.is_finite())
}

/// Returns how the finite, positive double `value` orders against the magnitude `limbs`,
/// which is not zero.
fn magnitude_order(value: f64, limbs: &[u64]) -> Ordering {
    let bits = value.to_bits();
    let biased = i32::try_from(bits >> 52).expect("11 bits");
    let fraction = bits & ((1 << 52) - 1);
    let (mantissa, exponent) = if biased == 0 {
        (fraction, -1074)
    } else {
        (fraction | 1 << 52, biased - 1075)
    };
    // The bit length of the double's whole part, or less for one below 1.
    let whole_bits = (64 - mantissa.leading_zeros()).cast_signed() + exponent;
    let int_bits = i32::try_from(bit_length(limbs)).expect("fewer than 2^31 bits");
    if whole_bits != int_bits {
        return whole_bits.cmp(&int_bits);
    }
    if exponent < 0 {
        let whole = mantissa >> exponent.unsigned_abs();
        let fraction = mantissa & ((1 << exponent.unsigned_abs()) - 1);
        return magnitudes(&[whole], limbs).then(if fraction == 0 {
            Ordering::Equal
        } else {
            Ordering::Greater
        });
    }
    // A double of more bits than its mantissa is whole: its mantissa shifted left.
    let mut whole = [0_u64; 18];
    let limb = usize::try_from(exponent / 64).expect("a whole double's exponent is not negative");
    let offset = exponent % 64;
    whole[limb] = mantissa << offset;
    if offset > 64 - MANTISSA_BITS.cast_signed() {
        whole[limb + 1] = mantissa >> (64 - offset);
    }
    magnitudes(&whole, limbs)
}

/// Returns the bit length of the magnitude `limbs`.
fn bit_length(limbs: &[u64]) -> usize {
    limbs.iter().rposition(|&limb| limb != 0).map_or(0, |top| {
        top * 64 + (64 - limbs[top].leading_zeros() as usize)
    })
}
