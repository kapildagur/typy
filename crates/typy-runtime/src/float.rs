//! `float`: an IEEE 754 double, its division, which raises for a divisor of zero, and its
//! shortest decimal digits as Ryu finds them (ADR-0053): the fewest digits that read back
//! as the same double, of those the closest to its exact value, and of two as close the
//! one whose last digit is even, as CPython's `repr()` writes it.

mod divide;
mod math;
mod power;
mod tables;

#[cfg(test)]
mod tests;

/// The bits of a double's mantissa, without its leading one.
const MANTISSA_BITS: u32 = 52;

/// The bits of a double's biased exponent, and its bias.
const EXPONENT_BITS: u32 = 11;
const BIAS: i32 = 1023;

/// The bits each multiplier of the tables holds.
const POW5_BITS: i32 = 125;

/// The shortest decimal of a double, its sign set aside: `digits` times ten to the
/// power of `exponent`, or 0 for zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Decimal {
    pub(crate) digits: u64,
    pub(crate) exponent: i32,
}

/// The interval of decimals that read back as a double, scaled to a power of ten: the
/// value `vr`, its upper end `vp` and its lower end `vm`, and whether the digits that
/// scaling dropped from the value and from the lower end were all zero.
struct Interval {
    vr: u64,
    vp: u64,
    vm: u64,
    exponent: i32,
    value_exact: bool,
    lower_exact: bool,
}

/// Returns the shortest decimal of the finite double `value`, whose sign it ignores.
pub(crate) fn shortest(value: f64) -> Decimal {
    let bits = value.to_bits();
    let mantissa = bits & ((1 << MANTISSA_BITS) - 1);
    let biased = (bits >> MANTISSA_BITS) & ((1 << EXPONENT_BITS) - 1);
    if biased == 0 && mantissa == 0 {
        return Decimal {
            digits: 0,
            exponent: 0,
        };
    }
    // Two more bits of exponent leave room for the interval's ends, half an ulp away.
    let (e2, m2) = if biased == 0 {
        (1 - BIAS - MANTISSA_BITS.cast_signed() - 2, mantissa)
    } else {
        let exponent = i32::try_from(biased).expect("11 bits");
        (
            exponent - BIAS - MANTISSA_BITS.cast_signed() - 2,
            (1 << MANTISSA_BITS) | mantissa,
        )
    };
    // An even mantissa reads back from either end of its interval, as reading a decimal
    // rounds a tie to even.
    let accept_bounds = m2 & 1 == 0;
    // The interval below is half as wide when the mantissa is the smallest of its
    // exponent, except for the smallest exponent.
    let mm_shift = u64::from(mantissa != 0 || biased <= 1);
    let interval = if e2 >= 0 {
        above_one(m2, e2, mm_shift, accept_bounds)
    } else {
        below_one(m2, e2, mm_shift, accept_bounds)
    };
    let (digits, removed) = if interval.value_exact || interval.lower_exact {
        exact_digits(&interval, accept_bounds)
    } else {
        rounded_digits(&interval)
    };
    Decimal {
        digits,
        exponent: interval.exponent + removed,
    }
}

/// Returns the interval of the double `m2` times 2^`e2`, for `e2` of zero or more, scaled
/// down by the power of ten one short of its width.
fn above_one(m2: u64, e2: i32, mm_shift: u64, accept_bounds: bool) -> Interval {
    let mv = 4 * m2;
    let q = log10_pow2(e2) - u32::from(e2 > 3);
    let power = q.cast_signed();
    let shift = -e2 + power + POW5_BITS + pow5_bits(power) - 1;
    let (vr, mut vp, vm) = scaled(m2, &tables::POW5_INVERSE[q as usize], shift, mm_shift);
    let (mut value_exact, mut lower_exact) = (false, false);
    // Only one of the value and its ends can be a multiple of five, if any.
    if q <= 21 {
        if mv.is_multiple_of(5) {
            value_exact = power_of_five_divides(mv, q);
        } else if accept_bounds {
            lower_exact = power_of_five_divides(mv - 1 - mm_shift, q);
        } else {
            vp -= u64::from(power_of_five_divides(mv + 2, q));
        }
    }
    Interval {
        vr,
        vp,
        vm,
        exponent: power,
        value_exact,
        lower_exact,
    }
}

/// Returns the interval of the double `m2` times 2^`e2`, for a negative `e2`, scaled up
/// by the power of ten one short of what makes it whole.
fn below_one(m2: u64, e2: i32, mm_shift: u64, accept_bounds: bool) -> Interval {
    let mv = 4 * m2;
    let q = log10_pow5(-e2) - u32::from(-e2 > 1);
    let power = q.cast_signed();
    let five = -e2 - power;
    let shift = power - (pow5_bits(five) - POW5_BITS);
    let index = usize::try_from(five).expect("a power of five of the table");
    let (vr, mut vp, vm) = scaled(m2, &tables::POW5[index], shift, mm_shift);
    let (mut value_exact, mut lower_exact) = (false, false);
    if q <= 1 {
        // The value is four times the mantissa, so it has two trailing zero bits.
        value_exact = true;
        if accept_bounds {
            lower_exact = mm_shift == 1;
        } else {
            vp -= 1;
        }
    } else if q < 63 {
        // The power of five is odd, so the product drops only zeros when the value has
        // `q` trailing zero bits.
        value_exact = mv & ((1 << q) - 1) == 0;
    }
    Interval {
        vr,
        vp,
        vm,
        exponent: power + e2,
        value_exact,
        lower_exact,
    }
}

/// Returns the digits and the number of digits removed, for an interval whose value or
/// lower end the scaling left exact: each digit removed is followed, so a value ending
/// in exactly 5 rounds to an even last digit.
fn exact_digits(interval: &Interval, accept_bounds: bool) -> (u64, i32) {
    let (mut vr, mut vp, mut vm) = (interval.vr, interval.vp, interval.vm);
    let (mut value_exact, mut lower_exact) = (interval.value_exact, interval.lower_exact);
    let mut removed = 0;
    let mut last = 0;
    while vp / 10 > vm / 10 {
        lower_exact &= vm.is_multiple_of(10);
        value_exact &= last == 0;
        last = vr % 10;
        (vr, vp, vm) = (vr / 10, vp / 10, vm / 10);
        removed += 1;
    }
    if lower_exact {
        while vm.is_multiple_of(10) {
            value_exact &= last == 0;
            last = vr % 10;
            (vr, vm) = (vr / 10, vm / 10);
            removed += 1;
        }
    }
    if value_exact && last == 5 && vr.is_multiple_of(2) {
        last = 4;
    }
    let outside = vr == vm && (!accept_bounds || !lower_exact);
    (vr + u64::from(outside || last >= 5), removed)
}

/// Returns the digits and the number of digits removed, for the common interval whose
/// value the scaling did not leave exact, so no tie can arise.
fn rounded_digits(interval: &Interval) -> (u64, i32) {
    let (mut vr, mut vp, mut vm) = (interval.vr, interval.vp, interval.vm);
    let mut removed = 0;
    let mut round_up = false;
    if vp / 100 > vm / 100 {
        round_up = vr % 100 >= 50;
        (vr, vp, vm) = (vr / 100, vp / 100, vm / 100);
        removed += 2;
    }
    while vp / 10 > vm / 10 {
        round_up = vr % 10 >= 5;
        (vr, vp, vm) = (vr / 10, vp / 10, vm / 10);
        removed += 1;
    }
    (vr + u64::from(vr == vm || round_up), removed)
}

/// Returns the value and the ends of its interval, four times `m2` and two above and
/// `1 + mm_shift` below it, each times the 128-bit `multiplier` and shifted right by
/// `shift` bits.
fn scaled(m2: u64, multiplier: &[u64; 2], shift: i32, mm_shift: u64) -> (u64, u64, u64) {
    let product = |m: u64| {
        let low = u128::from(m) * u128::from(multiplier[0]);
        let high = u128::from(m) * u128::from(multiplier[1]);
        let shifted = ((low >> 64) + high) >> (shift - 64);
        u64::try_from(shifted).expect("the scaled value fits a word")
    };
    (
        product(4 * m2),
        product(4 * m2 + 2),
        product(4 * m2 - 1 - mm_shift),
    )
}

/// Returns whether 5^`power` divides `value`.
fn power_of_five_divides(mut value: u64, power: u32) -> bool {
    let mut count = 0;
    while value.is_multiple_of(5) && count < power {
        value /= 5;
        count += 1;
    }
    count >= power
}

/// Returns the bits of 5^`exponent`, 1 for 5^0, for an exponent from 0 to 3528.
const fn pow5_bits(exponent: i32) -> i32 {
    ((exponent.cast_unsigned() * 1_217_359) >> 19).cast_signed() + 1
}

/// Returns the floor of log10(2^`exponent`), for an exponent from 0 to 1650.
const fn log10_pow2(exponent: i32) -> u32 {
    (exponent.cast_unsigned() * 78_913) >> 18
}

/// Returns the floor of log10(5^`exponent`), for an exponent from 0 to 2620.
const fn log10_pow5(exponent: i32) -> u32 {
    (exponent.cast_unsigned() * 732_923) >> 20
}
