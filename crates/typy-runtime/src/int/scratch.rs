//! The scratch area an `int` result is built in, limbs of 64 bits least significant
//! first: on the stack when two limbs hold it, which every result of two inline operands
//! fits, and allocated otherwise.

#![allow(unsafe_code, reason = "a scratch area of limbs is allocated and freed")]

use super::from_limbs;
use crate::alloc;

/// Returns what `work` returns of a scratch area of `capacity` zero limbs: on the stack
/// when two limbs hold it, else allocated and freed once `work` returns.
pub(super) fn with<R>(capacity: usize, work: impl FnOnce(&mut [u64]) -> R) -> R {
    let mut stack = [0_u64; 2];
    let allocated = (capacity > stack.len()).then(|| alloc::allocate(capacity * 8));
    let scratch: &mut [u64] = match allocated {
        // SAFETY: the allocation holds `capacity` limbs, aligned as a limb is.
        Some(pointer) => unsafe { core::slice::from_raw_parts_mut(pointer, capacity) },
        None => &mut stack[..capacity],
    };
    scratch.fill(0);
    let result = work(scratch);
    if let Some(pointer) = allocated {
        // SAFETY: the scratch area is what `allocate` gave for its size, and is no longer
        // read.
        unsafe { alloc::deallocate(pointer, capacity * 8) };
    }
    result
}

/// Returns the word of the value of sign `negative` whose magnitude `fill` writes into a
/// scratch area of `capacity` zero limbs: on the stack when two limbs hold it, else
/// allocated and freed once the word is made.
pub(crate) fn build(capacity: usize, negative: bool, fill: &dyn Fn(&mut [u64])) -> u64 {
    with(capacity, |scratch| {
        fill(scratch);
        from_limbs(negative, scratch)
    })
}
