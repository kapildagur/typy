//! The arithmetic of `int` values the code generator cannot do inline, on their signs and
//! magnitudes, limbs of 64 bits least significant first: each result is built in a
//! scratch area, on the stack when two limbs hold it, then made a word by `from_limbs`.

#![allow(unsafe_code, reason = "a scratch area of limbs is allocated and freed")]

#[cfg(test)]
mod tests;

use core::cmp::Ordering;

use super::{View, from_limbs, view};
use crate::alloc;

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

/// Returns the word of `left + right`: the magnitudes added when the signs agree, else
/// the smaller taken from the larger, whose sign the result has.
fn add(left: &View<'_>, right: &View<'_>) -> u64 {
    let (a, b) = (left.magnitude.limbs(), right.magnitude.limbs());
    if left.negative == right.negative {
        let (larger, smaller) = if a.len() >= b.len() { (a, b) } else { (b, a) };
        return build(larger.len() + 1, left.negative, &|scratch| {
            sum(scratch, larger, smaller);
        });
    }
    let (larger, smaller, negative) = match compare(a, b) {
        Ordering::Less => (b, a, right.negative),
        Ordering::Equal | Ordering::Greater => (a, b, left.negative),
    };
    build(larger.len(), negative, &|scratch| {
        difference(scratch, larger, smaller);
    })
}

/// Returns how two magnitudes compare, their high zero limbs ignored.
fn compare(a: &[u64], b: &[u64]) -> Ordering {
    let length = |limbs: &[u64]| {
        limbs
            .iter()
            .rposition(|&limb| limb != 0)
            .map_or(0, |last| last + 1)
    };
    let (a, b) = (&a[..length(a)], &b[..length(b)]);
    a.len()
        .cmp(&b.len())
        .then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

/// Returns the word of the value of sign `negative` whose magnitude `fill` writes into a
/// scratch area of `capacity` zero limbs: on the stack when two limbs hold it, else
/// allocated and freed once the word is made.
fn build(capacity: usize, negative: bool, fill: &dyn Fn(&mut [u64])) -> u64 {
    let mut stack = [0_u64; 2];
    let allocated = (capacity > stack.len()).then(|| alloc::allocate(capacity * 8));
    let scratch: &mut [u64] = match allocated {
        // SAFETY: the allocation holds `capacity` limbs, aligned as a limb is.
        Some(pointer) => unsafe { core::slice::from_raw_parts_mut(pointer, capacity) },
        None => &mut stack[..capacity],
    };
    scratch.fill(0);
    fill(scratch);
    let word = from_limbs(negative, scratch);
    if let Some(pointer) = allocated {
        // SAFETY: the scratch area is what `allocate` gave for its size, and is no longer
        // read.
        unsafe { alloc::deallocate(pointer, capacity * 8) };
    }
    word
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
