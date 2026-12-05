//! The arithmetic of big integers on their magnitudes, limbs of 64 bits least significant
//! first: each result is built in a scratch area, on the stack when two limbs hold it,
//! then made a word by `from_limbs`.

#![allow(unsafe_code, reason = "a scratch area of limbs is allocated and freed")]

use core::cmp::Ordering;

use super::{View, from_limbs};
use crate::alloc;

/// The magnitude of an `int`: one limb for an inline value, else the limbs of a big one.
pub(crate) enum Magnitude<'word> {
    Small(u64),
    Limbs(&'word [u64]),
}

impl Magnitude<'_> {
    /// Returns the magnitude's limbs, least significant first.
    pub(crate) fn limbs(&self) -> &[u64] {
        match self {
            Self::Small(value) => core::slice::from_ref(value),
            Self::Limbs(limbs) => limbs,
        }
    }
}

/// How the magnitudes of a sum combine.
#[derive(Clone, Copy)]
enum Operation {
    /// The operands have one sign: their magnitudes add.
    Add,
    /// They differ: the smaller magnitude is taken from the larger.
    Subtract,
}

/// Returns the word of `left + right`.
pub(crate) fn add(left: &View<'_>, right: &View<'_>) -> u64 {
    let (a, b) = (left.magnitude.limbs(), right.magnitude.limbs());
    if left.negative == right.negative {
        let (larger, smaller) = if a.len() >= b.len() { (a, b) } else { (b, a) };
        return build(
            larger.len() + 1,
            left.negative,
            Operation::Add,
            larger,
            smaller,
        );
    }
    match compare(a, b) {
        Ordering::Less => build(b.len(), right.negative, Operation::Subtract, b, a),
        Ordering::Equal | Ordering::Greater => {
            build(a.len(), left.negative, Operation::Subtract, a, b)
        }
    }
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

/// Returns the word of `operation` on `larger` and `smaller`, which has at most
/// `capacity` limbs and the sign `negative`.
fn build(
    capacity: usize,
    negative: bool,
    operation: Operation,
    larger: &[u64],
    smaller: &[u64],
) -> u64 {
    let mut stack = [0_u64; 2];
    let allocated = (capacity > stack.len()).then(|| alloc::allocate(capacity * 8));
    let scratch: &mut [u64] = match allocated {
        // SAFETY: the allocation holds `capacity` limbs, aligned as a limb is.
        Some(pointer) => unsafe { core::slice::from_raw_parts_mut(pointer, capacity) },
        None => &mut stack[..capacity],
    };
    match operation {
        Operation::Add => {
            let mut carry = false;
            for (index, limb) in scratch.iter_mut().enumerate() {
                let x = larger.get(index).copied().unwrap_or(0);
                let y = smaller.get(index).copied().unwrap_or(0);
                let (sum, first) = x.overflowing_add(y);
                let (sum, second) = sum.overflowing_add(u64::from(carry));
                *limb = sum;
                carry = first || second;
            }
        }
        Operation::Subtract => {
            let mut borrow = false;
            for (index, limb) in scratch.iter_mut().enumerate() {
                let y = smaller.get(index).copied().unwrap_or(0);
                let (difference, first) = larger[index].overflowing_sub(y);
                let (difference, second) = difference.overflowing_sub(u64::from(borrow));
                *limb = difference;
                borrow = first || second;
            }
        }
    }
    let word = from_limbs(negative, scratch);
    if let Some(pointer) = allocated {
        // SAFETY: the scratch area is what `allocate` gave for its size, and is no longer
        // read.
        unsafe { alloc::deallocate(pointer, capacity * 8) };
    }
    word
}
