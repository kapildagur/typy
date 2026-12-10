//! `float` division, which raises `ZeroDivisionError` for a divisor of zero, where IEEE
//! 754 would give an infinity or a NaN, as Python's does.

#![allow(
    unsafe_code,
    reason = "the division is exported by the C name generated code calls it by"
)]

use crate::exception::raise;

/// Gives, in `result`, `left / right` of two `float` values, and returns whether it
/// raised `ZeroDivisionError: division by zero` instead, for a divisor of zero, of
/// either sign.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_float_truediv(left: f64, right: f64, result: &mut f64) -> bool {
    if right == 0.0 {
        raise(b"ZeroDivisionError", b"division by zero");
        return true;
    }
    *result = left / right;
    false
}
