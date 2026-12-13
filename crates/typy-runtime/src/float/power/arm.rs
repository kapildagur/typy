//! Arm's double-precision `pow`, as glibc 2.28 and later and musl build it: a logarithm
//! of `x` from a table of 128 entries, carried with 15 bits more than a double, its
//! product with `y`, and an exponential from a table of 128 entries, within 0.52 units
//! in the last place. Each `multiply_add` is a place glibc's FMA build fuses, so one
//! body gives both builds' answers (ADR-0055).
//!
//! Ported from Arm's optimized-routines, `math/pow.c`:
//! Copyright (c) 2018, Arm Limited. SPDX-License-Identifier: MIT.

#![allow(
    clippy::inline_always,
    reason = "each step inlines into the variant compiled for FMA, so its multiply-adds \
              are the instruction rather than calls"
)]

#[cfg(test)]
mod tests;

use super::tables::{EXPONENTIALS, LOGARITHMS};
use super::variant::Arithmetic;

/// The bits of an index into either table.
const TABLE_BITS: u32 = 7;
const ENTRIES: u64 = 1 << TABLE_BITS;

/// The bits of the smallest argument of the logarithm's range, near 1/sqrt(2).
const OFFSET: u64 = 0x3FE6_9555_0000_0000;

/// The bits of one and of infinity, and of a double's sign.
const ONE: u64 = 0x3FF0_0000_0000_0000;
const INFINITY: u64 = 0x7FF0_0000_0000_0000;
const SIGN: u64 = 0x8000_0000_0000_0000;

/// What the exponential adds to the exponent of its scale to make a result negative.
const SIGN_BIAS: u64 = 0x800 << TABLE_BITS;

/// ln 2 in two parts, the first of 42 bits so a multiple of it by an exponent is exact.
const LN2_HIGH: f64 = f64::from_bits(0x3FE6_2E42_FEFA_3800);
const LN2_LOW: f64 = f64::from_bits(0x3D2E_F357_93C7_6730);

/// The coefficients of log1p(r) after r, scaled as the evaluation uses them, from
/// Arm's fit; the first is -1/2.
const LOG_POLYNOMIAL: [f64; 7] = [
    f64::from_bits(0xBFE0_0000_0000_0000),
    f64::from_bits(0xBFE5_5555_5555_5560),
    f64::from_bits(0x3FE0_0000_0000_0006),
    f64::from_bits(0x3FE9_9999_9959_554E),
    f64::from_bits(0xBFE5_5555_5529_A47A),
    f64::from_bits(0xBFF2_495B_9B48_45E9),
    f64::from_bits(0x3FF0_002B_8B26_3FC3),
];

/// 128/ln 2, and -ln 2/128 in two parts, the first of 42 bits.
const INVERSE_LN2_N: f64 = f64::from_bits(0x4067_1547_652B_82FE);
const NEGATIVE_LN2_HIGH_N: f64 = f64::from_bits(0xBF76_2E42_FEFA_0000);
const NEGATIVE_LN2_LOW_N: f64 = f64::from_bits(0xBD0C_F79A_BC9E_3B3A);

/// 1.5 * 2^52, whose addition rounds a double to a whole number in its low bits.
const SHIFT: f64 = f64::from_bits(0x4338_0000_0000_0000);

/// The coefficients of exp(r) - 1 - r, of r^2 to r^5, from Arm's fit.
const EXP_POLYNOMIAL: [f64; 4] = [
    f64::from_bits(0x3FDF_FFFF_FFFF_FDBD),
    f64::from_bits(0x3FC5_5555_5555_543C),
    f64::from_bits(0x3FA5_5555_CF17_2B91),
    f64::from_bits(0x3F81_1111_67A4_D017),
];

/// Returns `x` to the power of `y`, as C's `pow` gives it, in the variant `arithmetic`.
#[inline(always)]
pub(super) fn pow<A: Arithmetic>(arithmetic: A, x: f64, y: f64) -> f64 {
    let mut sign_bias = 0;
    let (mut ix, iy) = (x.to_bits(), y.to_bits());
    let (mut top_x, top_y) = (top12(ix), top12(iy));
    // x below 2^-1022, an infinity or a NaN, or |y| below 2^-65, 2^63 or more, or a NaN.
    if top_x.wrapping_sub(0x001) >= 0x7FF - 0x001
        || (top_y & 0x7FF).wrapping_sub(0x3BE) >= 0x43E - 0x3BE
    {
        if zero_infinity_or_nan(iy) {
            return special_exponent(x, y);
        }
        if zero_infinity_or_nan(ix) {
            let mut square = x * x;
            if ix >> 63 != 0 && whole(iy) == Whole::Odd {
                square = -square;
            }
            return if iy >> 63 != 0 { 1.0 / square } else { square };
        }
        if ix >> 63 != 0 {
            match whole(iy) {
                // glibc's invalid result, a NaN with the sign x86 gives 0/0.
                #[allow(clippy::eq_op, reason = "0/0 of x itself, as glibc makes its NaN")]
                Whole::No => return (x - x) / (x - x),
                Whole::Odd => sign_bias = SIGN_BIAS,
                Whole::Even => {}
            }
            ix &= !SIGN;
            top_x &= 0x7FF;
        }
        if (top_y & 0x7FF).wrapping_sub(0x3BE) >= 0x43E - 0x3BE {
            // An even y, so no sign: one, or 1 + y log x for a tiny y, or past the
            // range of a double.
            if ix == ONE {
                return 1.0;
            }
            if top_y & 0x7FF < 0x3BE {
                return if ix > ONE { 1.0 + y } else { 1.0 - y };
            }
            return if (ix > ONE) == (top_y < 0x800) {
                overflow(0)
            } else {
                underflow(0)
            };
        }
        if top_x == 0 {
            // A subnormal x, normalized with an exponent below the smallest.
            ix = (x * f64::from_bits(0x4330_0000_0000_0000)).to_bits() & !SIGN;
            ix = ix.wrapping_sub(52 << 52);
        }
    }
    let (high, low) = logarithm(arithmetic, ix);
    let (product, tail) = arithmetic.product(y, high, low);
    exponential(arithmetic, product, tail, sign_bias)
}

/// Returns `pow(x, y)` for a `y` of zero, an infinity or a NaN.
fn special_exponent(x: f64, y: f64) -> f64 {
    let (ix, iy) = (x.to_bits(), y.to_bits());
    if iy << 1 == 0 {
        return if signaling(x) { x + y } else { 1.0 };
    }
    if ix == ONE {
        return if signaling(y) { x + y } else { 1.0 };
    }
    if ix << 1 > INFINITY << 1 || iy << 1 > INFINITY << 1 {
        return x + y;
    }
    if ix << 1 == ONE << 1 {
        return 1.0;
    }
    if (ix << 1 < ONE << 1) == (iy >> 63 == 0) {
        return 0.0;
    }
    y * y
}

/// Returns the logarithm of the double of the bits `ix`, normalized below the smallest
/// exponent for a subnormal, as a rounded part and the 15 bits or so more after it.
#[inline(always)]
fn logarithm<A: Arithmetic>(arithmetic: A, ix: u64) -> (f64, f64) {
    // x = 2^k z, with z from OFFSET up to twice it, in the interval of its index.
    let reduced = ix.wrapping_sub(OFFSET);
    let index = usize::try_from(reduced >> (52 - TABLE_BITS) & (ENTRIES - 1)).expect("7 bits");
    #[allow(
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        reason = "the exponent is the arithmetic shift of the reduced bits, below 2^11"
    )]
    let k = (reduced as i64 >> 52) as f64;
    let iz = ix.wrapping_sub(reduced & 0xFFF << 52);
    let z = f64::from_bits(iz);
    let [inverse, log_c, log_c_tail] = LOGARITHMS[index].map(f64::from_bits);
    let a = LOG_POLYNOMIAL;
    // r = z/c - 1, exact: 1/c has few bits and |r| is below 1/128.
    let reduced = arithmetic.reduced(iz, z, inverse);
    let r = reduced.r;
    // k ln 2 + log c + r, its rounding error kept.
    let t1 = arithmetic.multiply_add(k, LN2_HIGH, log_c);
    let t2 = t1 + r;
    let low1 = arithmetic.multiply_add(k, LN2_LOW, log_c_tail);
    let low2 = t1 - t2 + r;
    let ar2 = r * (a[0] * r);
    let ar3 = r * ar2;
    // ... + a[0] r^2, its rounding errors kept.
    let (high, low3, low4) = arithmetic.square(t2, reduced, a[0]);
    let inner = arithmetic.multiply_add(
        ar2,
        arithmetic.multiply_add(r, a[6], a[5]),
        arithmetic.multiply_add(r, a[4], a[3]),
    );
    let polynomial = arithmetic.multiply_add(ar2, inner, arithmetic.multiply_add(r, a[2], a[1]));
    let low = arithmetic.multiply_add(ar3, polynomial, low1 + low2 + low3 + low4);
    let rounded = high + low;
    (rounded, high - rounded + low)
}

/// Returns exp(`x` + `tail`), negative when `sign_bias` is `SIGN_BIAS`, for a `tail`
/// below 2^-15 of `x`.
#[inline(always)]
fn exponential<A: Arithmetic>(arithmetic: A, x: f64, tail: f64, sign_bias: u64) -> f64 {
    let mut magnitude = top12(x.to_bits()) & 0x7FF;
    let tiny = top12(f64::from_bits(0x3C90_0000_0000_0000).to_bits());
    if magnitude.wrapping_sub(tiny) >= top12(512.0_f64.to_bits()) - tiny {
        if magnitude.wrapping_sub(tiny) >= 0x8000_0000 {
            // |x| below 2^-54: exp(x) rounds to 1 + x.
            let one = 1.0 + x;
            return if sign_bias == 0 { one } else { -one };
        }
        if magnitude >= top12(1024.0_f64.to_bits()) {
            return if x.to_bits() >> 63 == 0 {
                overflow(sign_bias)
            } else {
                underflow(sign_bias)
            };
        }
        // Large, and handled below.
        magnitude = 0;
    }
    // exp(x) = 2^(k/128) exp(r), with |r| at most ln 2/256.
    let shifted = arithmetic.multiply_add(INVERSE_LN2_N, x, SHIFT);
    let ki = shifted.to_bits();
    let kd = shifted - SHIFT;
    let r = arithmetic.multiply_add(
        kd,
        NEGATIVE_LN2_LOW_N,
        arithmetic.multiply_add(kd, NEGATIVE_LN2_HIGH_N, x),
    ) + tail;
    let index = usize::try_from(2 * (ki % ENTRIES)).expect("below 256");
    let top = ki.wrapping_add(sign_bias) << (52 - TABLE_BITS);
    let table_tail = f64::from_bits(EXPONENTIALS[index]);
    // A valid scale only while -1023 * 128 < k < 1024 * 128.
    let scale_bits = EXPONENTIALS[index + 1].wrapping_add(top);
    let r2 = r * r;
    let c = EXP_POLYNOMIAL;
    let sum = arithmetic.multiply_add(
        r2 * r2,
        arithmetic.multiply_add(r, c[3], c[2]),
        arithmetic.multiply_add(r2, arithmetic.multiply_add(r, c[1], c[0]), table_tail + r),
    );
    if magnitude == 0 {
        return near_the_edges(arithmetic, sum, scale_bits, ki);
    }
    let scale = f64::from_bits(scale_bits);
    arithmetic.multiply_add(scale, sum, scale)
}

/// Returns `scale * (1 + sum)` where the scale's exponent may have left its range:
/// above it for a positive k of `ki`, which may overflow, and below it otherwise, which
/// may fall among the subnormals, rounded once there.
#[inline(always)]
fn near_the_edges<A: Arithmetic>(arithmetic: A, sum: f64, scale_bits: u64, ki: u64) -> f64 {
    if ki & 0x8000_0000 == 0 {
        let scale = f64::from_bits(scale_bits.wrapping_sub(1009 << 52));
        return f64::from_bits(0x7F00_0000_0000_0000) * arithmetic.multiply_add(scale, sum, scale);
    }
    let scale_bits = scale_bits.wrapping_add(1022 << 52);
    let scale = f64::from_bits(scale_bits);
    // glibc's FMA build fuses neither of these, as the product has two uses.
    let product = scale * sum;
    let mut y = scale + product;
    if y.abs() < 1.0 {
        // Round y at the precision of the subnormal it becomes, before scaling it there.
        let one = if y < 0.0 { -1.0 } else { 1.0 };
        let low = scale - y + product;
        let high = one + y;
        let low = one - high + y + low;
        y = (high + low) - one;
        if y == 0.0 {
            y = f64::from_bits(scale_bits & SIGN);
        }
    }
    f64::from_bits(0x0010_0000_0000_0000) * y
}

/// Whether a double is a whole number, and whether odd.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whole {
    No,
    Odd,
    Even,
}

/// Returns whether the finite, non-zero double of the bits `iy` is a whole number.
fn whole(iy: u64) -> Whole {
    let exponent = iy >> 52 & 0x7FF;
    if exponent < 0x3FF {
        return Whole::No;
    }
    if exponent > 0x3FF + 52 {
        return Whole::Even;
    }
    let unit = 1 << (0x3FF + 52 - exponent);
    if iy & (unit - 1) != 0 {
        Whole::No
    } else if iy & unit != 0 {
        Whole::Odd
    } else {
        Whole::Even
    }
}

/// Returns the sign and the exponent of the double of the bits `bits`.
fn top12(bits: u64) -> u32 {
    u32::try_from(bits >> 52).expect("12 bits")
}

/// Returns whether the bits `bits` are those of a zero, an infinity or a NaN.
fn zero_infinity_or_nan(bits: u64) -> bool {
    (bits << 1).wrapping_sub(1) >= (INFINITY << 1) - 1
}

/// Returns whether `value` is a signaling NaN, as glibc tells one on x86.
fn signaling(value: f64) -> bool {
    (value.to_bits() ^ 0x0008_0000_0000_0000) << 1 > 0x7FF8_0000_0000_0000 << 1
}

/// Returns an infinity, negative when `sign_bias` is not zero, as an overflow makes it.
fn overflow(sign_bias: u64) -> f64 {
    let huge = f64::from_bits(0x7000_0000_0000_0000);
    (if sign_bias == 0 { huge } else { -huge }) * huge
}

/// Returns a zero, negative when `sign_bias` is not zero, as an underflow makes it.
fn underflow(sign_bias: u64) -> f64 {
    let tiny = f64::from_bits(0x1000_0000_0000_0000);
    (if sign_bias == 0 { tiny } else { -tiny }) * tiny
}
