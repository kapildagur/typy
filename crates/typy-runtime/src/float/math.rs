//! The C library's `floor` and `fmod`, computed here: the archive's `compiler_builtins`
//! also defines them, and the linker takes its definitions, which bring in Rust's
//! unwinding, before the C library's. Both are exact, as C's are.

#[cfg(test)]
mod tests;

/// The bits of a double's fraction, and the biased exponent of an infinity or a NaN.
const FRACTION_BITS: u32 = 52;
const SPECIAL: i32 = 0x7ff;

/// Returns the largest whole number not above `value`; a zero, an infinity and a NaN are
/// their own.
pub(super) fn floor(value: f64) -> f64 {
    let bits = value.to_bits();
    let exponent = biased(bits) - 1023;
    if exponent >= FRACTION_BITS.cast_signed() {
        return value;
    }
    if exponent < 0 {
        // A zero of either sign is not below zero, and keeps its sign.
        return if value >= 0.0 {
            0.0_f64.copysign(value)
        } else {
            -1.0
        };
    }
    let fraction = (1_u64 << (FRACTION_BITS - exponent.cast_unsigned())) - 1;
    if bits & fraction == 0 {
        return value;
    }
    let whole = f64::from_bits(bits & !fraction);
    if value < 0.0 { whole - 1.0 } else { whole }
}

/// Returns `left - n * right` for the whole `n` that leaves it below `right` in magnitude
/// with the sign of `left`, exactly, as C's `fmod`: NaN when `left` is infinite or a NaN,
/// or `right` is zero or a NaN.
pub(super) fn fmod(left: f64, right: f64) -> f64 {
    let (x, y) = (left.to_bits(), right.to_bits());
    let (mut x_exponent, mut y_exponent) = (biased(x), biased(y));
    if y << 1 == 0 || right.is_nan() || x_exponent == SPECIAL {
        return f64::NAN;
    }
    if x << 1 <= y << 1 {
        return if x << 1 == y << 1 { 0.0 * left } else { left };
    }
    let mut x_mantissa = normalized(x, &mut x_exponent);
    let y_mantissa = normalized(y, &mut y_exponent);
    // Long division, a bit at a time: each step keeps the dividend below twice the divisor.
    loop {
        if let Some(difference) = x_mantissa.checked_sub(y_mantissa) {
            if difference == 0 {
                return 0.0 * left;
            }
            x_mantissa = difference;
        }
        if x_exponent == y_exponent {
            break;
        }
        x_mantissa <<= 1;
        x_exponent -= 1;
    }
    let shift = x_mantissa.leading_zeros() - (63 - FRACTION_BITS);
    x_mantissa <<= shift;
    x_exponent -= shift.cast_signed();
    let magnitude = if x_exponent > 0 {
        (x_mantissa - (1 << FRACTION_BITS))
            | (u64::from(x_exponent.cast_unsigned()) << FRACTION_BITS)
    } else {
        x_mantissa >> (1 - x_exponent)
    };
    f64::from_bits(magnitude | (x & (1 << 63)))
}

/// Returns the biased exponent of the double `bits`.
fn biased(bits: u64) -> i32 {
    i32::try_from((bits >> FRACTION_BITS) & 0x7ff).expect("11 bits")
}

/// Returns the mantissa of the finite, nonzero double `bits` with its leading one at bit
/// 52, and sets `exponent`, its biased exponent, to match: below 1 for a subnormal.
fn normalized(bits: u64, exponent: &mut i32) -> u64 {
    let fraction = bits & ((1 << FRACTION_BITS) - 1);
    if *exponent != 0 {
        return fraction | 1 << FRACTION_BITS;
    }
    let shift = fraction.leading_zeros() - (63 - FRACTION_BITS);
    *exponent = 1 - shift.cast_signed();
    fraction << shift
}
