//! `<<` and `>>` of `int` values (EXP-05, LR 6.8): `a << n` is `a * 2**n` and `a >> n` is
//! `a // 2**n`, rounded towards negative infinity, on the sign and the magnitude. A
//! negative count raises `ValueError`, as CPython does. A count of 2^63 or more raises
//! `OverflowError` on a left shift of a value other than zero, and a smaller count whose
//! result needs more limbs than a big integer holds raises `MemoryError`; CPython raises
//! `OverflowError` from a count a few dozen below 2^63, so such counts raise
//! `MemoryError` here instead.

#[cfg(test)]
mod tests;

use super::scratch::build;
use super::{inline, view};
use crate::exception::raise;

/// The most limbs a big integer holds, as its length is a signed 32-bit number.
const MOST_LIMBS: u64 = i32::MAX as u64;

/// The count of a shift, read from its `int` word.
enum Count {
    /// A negative count.
    Negative,
    /// A count of 2^63 or more.
    Huge,
    /// A count below 2^63.
    Bits(u64),
}

/// Returns the count the `int` `word` holds.
fn count(word: u64) -> Count {
    let count = view(&word);
    if count.negative {
        return Count::Negative;
    }
    match count.magnitude.limbs() {
        &[bits] if bits < 1 << 63 => Count::Bits(bits),
        _ => Count::Huge,
    }
}

/// Raises `ValueError` for a negative count, and returns that it raised.
fn negative_count() -> bool {
    raise(b"ValueError", b"negative shift count");
    true
}

/// Gives, in `result`, `left << right` of two `int` words, a new reference the caller
/// owns, and returns whether it raised instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_lshift(left: u64, right: u64, result: &mut u64) -> bool {
    let bits = match count(right) {
        Count::Negative => return negative_count(),
        _ if left == 0 => {
            *result = 0;
            return false;
        }
        Count::Huge => {
            raise(b"OverflowError", b"too many digits in integer");
            return true;
        }
        Count::Bits(bits) => bits,
    };
    let value = view(&left);
    let limbs = value.magnitude.limbs();
    let (words, within) = (bits / 64, bits % 64);
    let capacity = limbs.len() as u64 + words + 1;
    if capacity > MOST_LIMBS {
        raise(b"MemoryError", b"");
        return true;
    }
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the capacity is below 2^31, so each of its parts fits a usize"
    )]
    let (words, capacity) = (words as usize, capacity as usize);
    *result = build(capacity, value.negative, &|scratch| {
        for (index, &limb) in limbs.iter().enumerate() {
            scratch[index + words] |= limb << within;
            if within > 0 {
                scratch[index + words + 1] |= limb >> (64 - within);
            }
        }
    });
    false
}

/// Gives, in `result`, `left >> right` of two `int` words, a new reference the caller
/// owns, and returns whether it raised instead. A negative value shifted out to nothing is
/// -1, as the floor of a negative fraction is.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_rshift(left: u64, right: u64, result: &mut u64) -> bool {
    let value = view(&left);
    let limbs = value.magnitude.limbs();
    let nothing = if value.negative { inline(-1) } else { 0 };
    let bits = match count(right) {
        Count::Negative => return negative_count(),
        Count::Huge => {
            *result = nothing;
            return false;
        }
        Count::Bits(bits) => bits,
    };
    let (words, within) = (bits / 64, bits % 64);
    if words >= limbs.len() as u64 {
        *result = nothing;
        return false;
    }
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the count of whole limbs is below the value's own number of limbs"
    )]
    let words = words as usize;
    // A negative value whose shifted-out bits are not all zero rounds away from zero.
    let lost = limbs[..words].iter().any(|&limb| limb != 0)
        || (within > 0 && limbs[words] << (64 - within) != 0);
    let round = value.negative && lost;
    *result = build(limbs.len() - words + 1, value.negative, &|scratch| {
        for (index, limb) in scratch.iter_mut().enumerate() {
            let low = limbs.get(index + words).copied().unwrap_or(0);
            let high = limbs.get(index + words + 1).copied().unwrap_or(0);
            *limb = if within == 0 {
                low
            } else {
                (low >> within) | (high << (64 - within))
            };
        }
        if round {
            for limb in scratch.iter_mut() {
                let (sum, carry) = limb.overflowing_add(1);
                *limb = sum;
                if !carry {
                    break;
                }
            }
        }
    });
    false
}
