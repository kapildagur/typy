//! `float ** float`, as CPython's `float_pow` gives it: the zeros, the infinities, the
//! NaNs and a negative base with a whole exponent handled first, then the C library's
//! `pow`, which `power/arm.rs` computes as glibc does on this CPU (ADR-0055). Zero to a
//! negative power raises `ZeroDivisionError`, and a result past the largest double
//! `OverflowError`. The checker accepts no power whose result may be a `complex`, so a
//! negative base comes with a whole exponent here (EXP-04).

#![allow(
    unsafe_code,
    reason = "the operation is exported by the C name generated code calls it by"
)]

mod arm;
mod tables;
mod variant;

#[cfg(test)]
mod tests;

use super::math::fmod;
use crate::exception::raise;
use variant::{Fused, Plain};

/// Why a power raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    /// `ZeroDivisionError: zero to a negative power`.
    ZeroToNegative,
    /// `OverflowError: (34, 'Numerical result out of range')`, C's `ERANGE`.
    Overflow,
}

/// Gives, in `result`, `left ** right` of two `float` values, and returns whether it
/// raised instead: `ZeroDivisionError: zero to a negative power` for a base of zero and
/// a negative exponent, and `OverflowError: (34, 'Numerical result out of range')` for
/// a result past the largest double.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_float_pow(left: f64, right: f64, result: &mut f64) -> bool {
    match chosen(left, right, variant::fused()) {
        Ok(value) => {
            *result = value;
            false
        }
        Err(Refusal::ZeroToNegative) => {
            raise(b"ZeroDivisionError", b"zero to a negative power");
            true
        }
        Err(Refusal::Overflow) => {
            raise(b"OverflowError", b"(34, 'Numerical result out of range')");
            true
        }
    }
}

/// Returns `base ** exponent` with the fused variant of `pow` when `fused` holds it, the
/// plain one otherwise.
fn chosen(base: f64, exponent: f64, fused: Option<Fused>) -> Result<f64, Refusal> {
    match fused {
        // SAFETY: a `Fused` exists only on a CPU with FMA, which `fused_pow` needs.
        Some(fused) => power(base, exponent, |x, y| unsafe { fused_pow(fused, x, y) }),
        None => power(base, exponent, |x, y| arm::pow(Plain, x, y)),
    }
}

/// Returns `pow(x, y)` in the fused variant, compiled for FMA, which a `Fused` proves
/// the CPU has.
#[target_feature(enable = "fma")]
fn fused_pow(fused: Fused, x: f64, y: f64) -> f64 {
    arm::pow(fused, x, y)
}

/// Returns `base ** exponent` as CPython's `float_pow` gives it, with `pow` the C
/// library's, or why it raised.
#[allow(clippy::float_cmp, reason = "CPython compares with one exactly")]
fn power(base: f64, exponent: f64, pow: impl Fn(f64, f64) -> f64) -> Result<f64, Refusal> {
    if exponent == 0.0 {
        return Ok(1.0);
    }
    if base.is_nan() {
        return Ok(base);
    }
    if exponent.is_nan() {
        return Ok(if base == 1.0 { 1.0 } else { exponent });
    }
    if exponent.is_infinite() {
        let magnitude = base.abs();
        return Ok(if magnitude == 1.0 {
            1.0
        } else if (exponent > 0.0) == (magnitude > 1.0) {
            exponent.abs()
        } else {
            0.0
        });
    }
    if base.is_infinite() {
        let odd = odd(exponent);
        return Ok(match (exponent > 0.0, odd) {
            (true, true) => base,
            (true, false) => base.abs(),
            (false, true) => 0.0_f64.copysign(base),
            (false, false) => 0.0,
        });
    }
    if base == 0.0 {
        if exponent < 0.0 {
            return Err(Refusal::ZeroToNegative);
        }
        return Ok(if odd(exponent) { base } else { 0.0 });
    }
    let negate = base < 0.0 && odd(exponent);
    let magnitude = base.abs();
    if magnitude == 1.0 {
        return Ok(if negate { -1.0 } else { 1.0 });
    }
    // `pow` sets `ERANGE` for a result past the largest double, which is infinite, and
    // for one that underflows to zero, which CPython lets pass.
    let value = pow(magnitude, exponent);
    if value.is_infinite() {
        return Err(Refusal::Overflow);
    }
    Ok(if negate { -value } else { value })
}

/// Returns whether the finite `value` is an odd whole number, as CPython's
/// `DOUBLE_IS_ODD_INTEGER` tells it.
#[allow(
    clippy::float_cmp,
    reason = "the remainder is exact, so it is one exactly or not"
)]
fn odd(value: f64) -> bool {
    fmod(value.abs(), 2.0) == 1.0
}
