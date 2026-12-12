//! `int`: a 64-bit word, the value shifted left by one when it fits in 63 bits, or the
//! address of a big integer with its lowest bit set (DAT-01). A big integer holds its
//! sign and its 64-bit limbs, least significant first, with no high zero limb, as the
//! lexer's `Integer` does (ADR-0021), so each value has one form.

#![allow(
    unsafe_code,
    reason = "a big integer is read and written through its address"
)]

mod arith;
mod bits;
mod compare;
mod divide;
mod float;
mod scratch;
mod shift;
#[cfg(test)]
mod tests;
mod truediv;

use core::ptr;

pub(crate) use scratch::build;

use crate::alloc;
use crate::object::Header;

/// The kind of a big integer's header.
pub(crate) const KIND: u32 = 1;

/// The largest magnitude of a positive inline `int`, 2^62 - 1, and of a negative one,
/// 2^62.
const INLINE_POSITIVE: u64 = (1 << 62) - 1;
const INLINE_NEGATIVE: u64 = 1 << 62;

/// A big integer on the heap, or compiled into the program: its header, its signed
/// length in limbs, negative for a negative number, the limbs it has room for, then its
/// limbs.
#[repr(C)]
pub(crate) struct BigInt {
    header: Header,
    length: i32,
    capacity: u32,
    limbs: [u64; 0],
}

/// The bytes a big integer of `capacity` limbs takes.
const fn size(capacity: usize) -> usize {
    size_of::<BigInt>() + capacity * 8
}

/// Returns the word of `value`, which fits in 63 bits.
pub(crate) const fn inline(value: i64) -> u64 {
    (value << 1).cast_unsigned()
}

/// The magnitude of an `int`: one limb for an inline value, else the limbs of a big one,
/// least significant first.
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

/// A value an `int` word holds, read for arithmetic and text: its sign and its magnitude.
pub(crate) struct View<'word> {
    pub(crate) negative: bool,
    pub(crate) magnitude: Magnitude<'word>,
}

/// Returns what `word` holds.
pub(crate) fn view(word: &u64) -> View<'_> {
    if word & 1 == 0 {
        let value = word.cast_signed() >> 1;
        return View {
            negative: value < 0,
            magnitude: Magnitude::Small(value.unsigned_abs()),
        };
    }
    let big = (word & !1) as *const BigInt;
    // SAFETY: a word with its lowest bit set is the address of a live big integer, whose
    // limbs follow its fields, as many as its length says.
    unsafe {
        let length = (*big).length;
        let limbs = ptr::addr_of!((*big).limbs).cast::<u64>();
        View {
            negative: length < 0,
            magnitude: Magnitude::Limbs(core::slice::from_raw_parts(
                limbs,
                length.unsigned_abs() as usize,
            )),
        }
    }
}

/// Returns the word of the value of sign `negative` and magnitude `limbs`, least
/// significant first: inline when it fits in 63 bits, else a new big integer.
pub(crate) fn from_limbs(negative: bool, limbs: &[u64]) -> u64 {
    let used = limbs
        .iter()
        .rposition(|&limb| limb != 0)
        .map_or(0, |last| last + 1);
    let limbs = &limbs[..used];
    match limbs {
        [] => 0,
        &[limb] if negative && limb <= INLINE_NEGATIVE => inline(0_i64.wrapping_sub_unsigned(limb)),
        &[limb] if !negative && limb <= INLINE_POSITIVE => inline(limb.cast_signed()),
        _ => {
            let big = alloc::allocate(size(limbs.len())).cast::<BigInt>();
            let length = i32::try_from(limbs.len()).expect("fewer than 2^31 limbs");
            // SAFETY: the allocation holds the fields and the limbs, aligned to 16.
            unsafe {
                big.write(BigInt {
                    header: Header::new(KIND),
                    length: if negative { -length } else { length },
                    capacity: length.cast_unsigned(),
                    limbs: [],
                });
                let start = ptr::addr_of_mut!((*big).limbs).cast::<u64>();
                ptr::copy_nonoverlapping(limbs.as_ptr(), start, limbs.len());
            }
            big as u64 | 1
        }
    }
}

/// Ends a reference to the `int` `word`, freeing a big integer at its last.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_release(word: u64) {
    if word & 1 == 0 {
        return;
    }
    let big = (word & !1) as *mut BigInt;
    // SAFETY: the word is the address of a live big integer the caller holds a reference
    // to; its capacity says how much was allocated.
    unsafe {
        if (*big).header.release() {
            alloc::deallocate(big.cast::<u64>(), size((*big).capacity as usize));
        }
    }
}

/// Adds a reference to the `int` `word`, which counts only for a big integer.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_retain(word: u64) {
    if word & 1 == 0 {
        return;
    }
    let big = (word & !1) as *mut BigInt;
    // SAFETY: the word is the address of a live big integer the caller holds a reference
    // to.
    unsafe { (*big).header.retain() };
}
