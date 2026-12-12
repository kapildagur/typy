//! `float` division, floor division and modulo, which raise `ZeroDivisionError` for a
//! divisor of zero, where IEEE 754 would give an infinity or a NaN, as Python's do. The
//! floor quotient and the remainder are those of CPython's `_float_div_mod`: the
//! remainder takes the sign of the divisor, and the quotient snaps to the whole number
//! nearest `(left - remainder) / right`, which rounding may leave just off one.

#![allow(
    unsafe_code,
    reason = "each operation is exported by the C name generated code calls it by"
)]

use super::math::{floor, fmod};
use crate::exception::raise;

/// Gives, in `result`, `left / right` of two `float` values, and returns whether it
/// raised `ZeroDivisionError: division by zero` instead, for a divisor of zero, of
/// either sign.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_float_truediv(left: f64, right: f64, result: &mut f64) -> bool {
    if by_zero(right) {
        return true;
    }
    *result = left / right;
    false
}

/// Gives, in `result`, `left // right` of two `float` values, and returns whether it
/// raised `ZeroDivisionError: division by zero` instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_float_floordiv(left: f64, right: f64, result: &mut f64) -> bool {
    if by_zero(right) {
        return true;
    }
    *result = floor_quotient(left, right);
    false
}

/// Gives, in `result`, `left % right` of two `float` values, and returns whether it
/// raised `ZeroDivisionError: division by zero` instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_float_mod(left: f64, right: f64, result: &mut f64) -> bool {
    if by_zero(right) {
        return true;
    }
    *result = signed(fmod(left, right), right).0;
    false
}

/// Returns whether `divisor` is zero, of either sign, having raised for it.
fn by_zero(divisor: f64) -> bool {
    if divisor != 0.0 {
        return false;
    }
    raise(b"ZeroDivisionError", b"division by zero");
    true
}

/// Returns `modulo`, what `fmod` gave of a division by `right`, with the sign of `right`,
/// and whether it had the other sign, which the floor quotient counts one lower for.
fn signed(modulo: f64, right: f64) -> (f64, bool) {
    // A NaN is not zero, as C's test of it is not, and has no sign to differ in.
    if modulo == 0.0 {
        // fmod's zero takes the sign of the dividend; Python's takes the divisor's.
        return (0.0_f64.copysign(right), false);
    }
    if (right < 0.0) != (modulo < 0.0) {
        return (modulo + right, true);
    }
    (modulo, false)
}

/// Returns `left // right` for a divisor not zero: a zero quotient takes the sign of the
/// true one.
fn floor_quotient(left: f64, right: f64) -> f64 {
    let modulo = fmod(left, right);
    let mut quotient = (left - modulo) / right;
    if signed(modulo, right).1 {
        quotient -= 1.0;
    }
    if quotient == 0.0 {
        return 0.0_f64.copysign(left / right);
    }
    let whole = floor(quotient);
    if quotient - whole > 0.5 {
        whole + 1.0
    } else {
        whole
    }
}
