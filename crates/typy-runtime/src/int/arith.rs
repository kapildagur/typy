//! The arithmetic of `int` values the code generator cannot do inline, on their signs and
//! magnitudes, limbs of 64 bits least significant first, each result built in a scratch
//! area.

#[cfg(test)]
mod tests;

use core::cmp::Ordering;

use super::compare::magnitudes;
use super::scratch::build;
use super::{View, from_limbs, inline, typy_int_release, typy_int_retain, view};

/// Returns the sum of two `int` words, which the code generator calls when either is a
/// big integer or their inline sum overflows.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_add(left: u64, right: u64) -> u64 {
    add(&view(&left), &view(&right))
}

/// Returns the difference of two `int` words, which the code generator calls when either
/// is a big integer or their inline difference overflows: the sum of `left` and `right`
/// with its sign turned.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_sub(left: u64, right: u64) -> u64 {
    let mut subtrahend = view(&right);
    subtrahend.negative = !subtrahend.negative;
    add(&view(&left), &subtrahend)
}

/// Returns the product of two `int` words, which the code generator calls when either is
/// a big integer or their inline product overflows. Its magnitude has at most as many
/// limbs as both operands together.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_mul(left: u64, right: u64) -> u64 {
    let (left, right) = (view(&left), view(&right));
    let (a, b) = (left.magnitude.limbs(), right.magnitude.limbs());
    build(
        a.len() + b.len(),
        left.negative != right.negative,
        &|scratch| {
            product(scratch, a, b);
        },
    )
}

/// Returns `base ** exponent` of two `int` words, the exponent zero or more, which the
/// code generator always calls: by squaring, as CPython's `long_pow` does, the base
/// squared for each bit of the exponent and multiplied in for each bit set, each
/// partial result released once used. A negative exponent gives a `float`, which the
/// generated code makes instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_pow(base: u64, exponent: u64) -> u64 {
    let exponent = view(&exponent);
    let limbs = exponent.magnitude.limbs();
    let bits = limbs.len() * 64 - limbs.last().map_or(64, |top| top.leading_zeros() as usize);
    let mut result = inline(1);
    typy_int_retain(base);
    let mut square = base;
    for bit in 0..bits {
        if limbs[bit / 64] >> (bit % 64) & 1 == 1 {
            let next = typy_int_mul(result, square);
            typy_int_release(result);
            result = next;
        }
        if bit + 1 < bits {
            let next = typy_int_mul(square, square);
            typy_int_release(square);
            square = next;
        }
    }
    typy_int_release(square);
    result
}

/// Returns the negation of an `int` word, which the code generator calls when it is a
/// big integer or the smallest inline value, -2^62, whose negation does not fit inline.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_neg(word: u64) -> u64 {
    let value = view(&word);
    from_limbs(!value.negative, value.magnitude.limbs())
}

/// Returns the absolute value of an `int` word, which the code generator calls when it is
/// a big integer or the smallest inline value, -2^62, whose absolute value does not fit
/// inline. A value that is not negative is itself, given with a new reference, as
/// CPython gives it, so only a negative big integer is copied.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_abs(word: u64) -> u64 {
    let value = view(&word);
    if !value.negative {
        typy_int_retain(word);
        return word;
    }
    from_limbs(false, value.magnitude.limbs())
}

/// Returns the word of `left + right`: the magnitudes added when the signs agree, else
/// the smaller taken from the larger, whose sign the result has.
pub(super) fn add(left: &View<'_>, right: &View<'_>) -> u64 {
    let (a, b) = (left.magnitude.limbs(), right.magnitude.limbs());
    if left.negative == right.negative {
        let (larger, smaller) = if a.len() >= b.len() { (a, b) } else { (b, a) };
        return build(larger.len() + 1, left.negative, &|scratch| {
            sum(scratch, larger, smaller);
        });
    }
    let (larger, smaller, negative) = match magnitudes(a, b) {
        Ordering::Less => (b, a, right.negative),
        Ordering::Equal | Ordering::Greater => (a, b, left.negative),
    };
    build(larger.len(), negative, &|scratch| {
        difference(scratch, larger, smaller);
    })
}

/// Writes `larger + smaller` into `scratch`, one limb longer than `larger`.
fn sum(scratch: &mut [u64], larger: &[u64], smaller: &[u64]) {
    let mut carry = false;
    for (index, limb) in scratch.iter_mut().enumerate() {
        let x = larger.get(index).copied().unwrap_or(0);
        let y = smaller.get(index).copied().unwrap_or(0);
        let (total, first) = x.overflowing_add(y);
        let (total, second) = total.overflowing_add(u64::from(carry));
        *limb = total;
        carry = first || second;
    }
}

/// Writes `larger - smaller` into `scratch`, as long as `larger`, which is not the
/// smaller magnitude.
fn difference(scratch: &mut [u64], larger: &[u64], smaller: &[u64]) {
    let mut borrow = false;
    for (index, limb) in scratch.iter_mut().enumerate() {
        let y = smaller.get(index).copied().unwrap_or(0);
        let (result, first) = larger[index].overflowing_sub(y);
        let (result, second) = result.overflowing_sub(u64::from(borrow));
        *limb = result;
        borrow = first || second;
    }
}

/// Adds `a * b` into `scratch`, zero limbs as long as both together, by long
/// multiplication: each limb of `a` times `b`, shifted to its place. A limb's product,
/// with the limb it lands on and the carry, is below 2^128, so it never overflows.
fn product(scratch: &mut [u64], a: &[u64], b: &[u64]) {
    for (shift, &x) in a.iter().enumerate() {
        let mut carry = 0_u64;
        for (index, &y) in b.iter().enumerate() {
            let place = shift + index;
            let total =
                u128::from(x) * u128::from(y) + u128::from(scratch[place]) + u128::from(carry);
            scratch[place] = u64::try_from(total & u128::from(u64::MAX)).expect("a limb");
            carry = u64::try_from(total >> 64).expect("a limb");
        }
        scratch[shift + b.len()] = carry;
    }
}
