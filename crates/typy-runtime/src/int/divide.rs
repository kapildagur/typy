//! `//` and `%` of `int` values (EXP-03, LR 6.7): floor division and the modulo whose
//! sign is the divisor's, from the quotient and the remainder of the magnitudes, which
//! Knuth's algorithm D finds limb by limb (The Art of Computer Programming, volume 2,
//! 4.3.1), or one division of a 128-bit number by a limb for a divisor of one limb. A
//! divisor of zero raises `ZeroDivisionError: division by zero`.

#[cfg(test)]
mod tests;

use core::cmp::Ordering;

use super::compare::magnitudes;
use super::scratch::{build, with};
use super::view;
use crate::exception::raise;

/// The result `typy_int_floordiv` or `typy_int_mod` gives.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wanted {
    Quotient,
    Remainder,
}

/// Gives, in `result`, `left // right` of two `int` words, a new reference the caller
/// owns, and returns whether it raised instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_floordiv(left: u64, right: u64, result: &mut u64) -> bool {
    divided(left, right, result, Wanted::Quotient)
}

/// Gives, in `result`, `left % right` of two `int` words, a new reference the caller
/// owns, and returns whether it raised instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_mod(left: u64, right: u64, result: &mut u64) -> bool {
    divided(left, right, result, Wanted::Remainder)
}

/// Gives, in `result`, the `wanted` part of the floor division of `left` by `right`, and
/// returns whether it raised. With `q` and `r` the quotient and the remainder of the
/// magnitudes, operands of one sign give `q` and `r` with that sign; operands of two
/// signs give `-q` and 0 when `r` is 0, else `-(q + 1)` and `|right| - r` with the
/// divisor's sign, so the remainder always takes the divisor's sign, as Python's does.
fn divided(left: u64, right: u64, result: &mut u64, wanted: Wanted) -> bool {
    if right == 0 {
        raise(b"ZeroDivisionError", b"division by zero");
        return true;
    }
    let (dividend, divisor) = (view(&left), view(&right));
    let (a, b) = (dividend.magnitude.limbs(), divisor.magnitude.limbs());
    let differ = dividend.negative != divisor.negative;
    *result = match wanted {
        Wanted::Quotient => build(a.len() + 1, differ, &|quotient| {
            let inexact = divide(a, b, quotient, None);
            if differ && inexact {
                increment(quotient);
            }
        }),
        Wanted::Remainder => build(b.len(), divisor.negative, &|remainder| {
            let inexact = with(a.len(), |quotient| {
                divide(a, b, quotient, Some(&mut *remainder))
            });
            if differ && inexact {
                complement(b, remainder);
            }
        }),
    };
    false
}

/// Writes the quotient of the magnitudes `a` by `b`, which is not zero, to `quotient`,
/// and their remainder to `remainder` when it is given, each least significant first in
/// zeroed limbs, at least as many as `a` and `b` have; and returns whether the remainder
/// is not zero.
pub(super) fn divide(
    a: &[u64],
    b: &[u64],
    quotient: &mut [u64],
    remainder: Option<&mut [u64]>,
) -> bool {
    if magnitudes(a, b) == Ordering::Less {
        if let Some(remainder) = remainder {
            remainder[..a.len()].copy_from_slice(a);
        }
        return a.iter().any(|&limb| limb != 0);
    }
    if let [divisor] = b {
        let left = by_limb(a, *divisor, quotient);
        if let Some(remainder) = remainder {
            remainder[0] = left;
        }
        return left != 0;
    }
    with(a.len() + 1 + b.len(), |work| {
        let (normal_a, normal_b) = work.split_at_mut(a.len() + 1);
        let shift = b[b.len() - 1].leading_zeros();
        shifted_left(a, shift, normal_a);
        shifted_left(b, shift, normal_b);
        long_division(normal_a, normal_b, quotient);
        // The remainder is what is left of the dividend's low limbs, shifted back.
        let left = &normal_a[..b.len()];
        if let Some(remainder) = remainder {
            for (index, limb) in remainder.iter_mut().enumerate().take(b.len()) {
                let high = left.get(index + 1).copied().unwrap_or(0);
                *limb = if shift == 0 {
                    left[index]
                } else {
                    (left[index] >> shift) | (high << (64 - shift))
                };
            }
        }
        left.iter().any(|&limb| limb != 0)
    })
}

/// Writes the quotient of `a` by the limb `divisor` to `quotient`, and returns the
/// remainder.
#[allow(
    clippy::cast_possible_truncation,
    reason = "the remainder so far is below the divisor, so each quotient fits a limb"
)]
fn by_limb(a: &[u64], divisor: u64, quotient: &mut [u64]) -> u64 {
    let mut left = 0_u64;
    for index in (0..a.len()).rev() {
        let number = (u128::from(left) << 64) | u128::from(a[index]);
        quotient[index] = (number / u128::from(divisor)) as u64;
        left = (number % u128::from(divisor)) as u64;
    }
    left
}

/// Writes `limbs` shifted left by `shift` bits, below 64, to `into`, which has room for
/// the limb the shift may carry out.
pub(super) fn shifted_left(limbs: &[u64], shift: u32, into: &mut [u64]) {
    let mut carried = 0;
    for (index, &limb) in limbs.iter().enumerate() {
        into[index] = (limb << shift) | carried;
        carried = if shift == 0 { 0 } else { limb >> (64 - shift) };
    }
    if let Some(last) = into.get_mut(limbs.len()) {
        *last = carried;
    }
}

/// Divides `a`, whose last limb is room for its top, by `b`, of two limbs or more whose
/// top bit is set, as algorithm D does: each limb of the quotient, from the highest,
/// estimated from the top two limbs of what is left over the top limb of `b`, corrected
/// with the second limb of `b`, then multiplied by `b` and subtracted, and `b` added
/// back in the rare case that left too little. What is left of `a` is the remainder.
fn long_division(a: &mut [u64], b: &[u64], quotient: &mut [u64]) {
    let n = b.len();
    let (top, second) = (u128::from(b[n - 1]), u128::from(b[n - 2]));
    for j in (0..a.len() - n).rev() {
        let number = (u128::from(a[j + n]) << 64) | u128::from(a[j + n - 1]);
        let mut estimate = number / top;
        let mut rest = number % top;
        while estimate >> 64 != 0 || estimate * second > ((rest << 64) | u128::from(a[j + n - 2])) {
            estimate -= 1;
            rest += top;
            if rest >> 64 != 0 {
                break;
            }
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the corrections leave the estimate below 2^64, as Knuth's theorem B shows"
        )]
        let mut digit = estimate as u64;
        if subtract_product(&mut a[j..=j + n], b, digit) {
            digit -= 1;
            add_back(&mut a[j..=j + n], b);
        }
        quotient[j] = digit;
    }
}

/// Subtracts `digit` times `b` from `window`, one limb longer than `b`, and returns
/// whether it went below zero.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a product of two limbs and a carry is split into its two limbs"
)]
fn subtract_product(window: &mut [u64], b: &[u64], digit: u64) -> bool {
    let (mut carry, mut borrow) = (0_u64, false);
    for (place, &limb) in window.iter_mut().zip(b) {
        let product = u128::from(digit) * u128::from(limb) + u128::from(carry);
        carry = (product >> 64) as u64;
        let (difference, under) = place.overflowing_sub(product as u64);
        let (difference, under_again) = difference.overflowing_sub(u64::from(borrow));
        *place = difference;
        borrow = under || under_again;
    }
    let last = window.len() - 1;
    let (difference, under) = window[last].overflowing_sub(carry);
    let (difference, under_again) = difference.overflowing_sub(u64::from(borrow));
    window[last] = difference;
    under || under_again
}

/// Adds `b` back to `window`, one limb longer than `b`, dropping the carry out of its
/// top, which cancels the borrow `subtract_product` left.
fn add_back(window: &mut [u64], b: &[u64]) {
    let mut carry = false;
    for (place, &limb) in window.iter_mut().zip(b) {
        let (sum, over) = place.overflowing_add(limb);
        let (sum, over_again) = sum.overflowing_add(u64::from(carry));
        *place = sum;
        carry = over || over_again;
    }
    let last = window.len() - 1;
    window[last] = window[last].wrapping_add(u64::from(carry));
}

/// Adds one to the magnitude `limbs`, which has room for the carry.
fn increment(limbs: &mut [u64]) {
    for limb in limbs {
        let (sum, over) = limb.overflowing_add(1);
        *limb = sum;
        if !over {
            break;
        }
    }
}

/// Turns the remainder `limbs`, not zero and below `b`, into `b` minus it.
fn complement(b: &[u64], limbs: &mut [u64]) {
    let mut borrow = false;
    for (place, &limb) in limbs.iter_mut().zip(b) {
        let (difference, under) = limb.overflowing_sub(*place);
        let (difference, under_again) = difference.overflowing_sub(u64::from(borrow));
        *place = difference;
        borrow = under || under_again;
    }
}
