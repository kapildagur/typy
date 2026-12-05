//! The text of an `int` in decimal, as `str()` writes it: a big one by dividing its
//! magnitude by 10^19 again and again, each remainder 19 digits.

#![allow(
    unsafe_code,
    reason = "scratch areas of limbs and digits are allocated and freed"
)]

use super::{Magnitude, view};
use crate::alloc;
use crate::str::Str;

/// The largest power of ten a limb holds, and its digits.
const CHUNK: u64 = 10_000_000_000_000_000_000;
const CHUNK_DIGITS: usize = 19;

/// Returns the `str` of the `int` `word`.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_from_int(word: u64) -> Str {
    let value = view(&word);
    match value.magnitude {
        Magnitude::Small(magnitude) => {
            let mut buffer = [0_u8; 21];
            let start = digits(magnitude, &mut buffer, value.negative);
            Str::from_ascii(&buffer[start..])
        }
        Magnitude::Limbs(limbs) => big(value.negative, limbs),
    }
}

/// Writes `value` in decimal at the end of `buffer`, after a `-` when `negative`, and
/// returns where the text starts.
fn digits(mut value: u64, buffer: &mut [u8], negative: bool) -> usize {
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = b'0' + u8::try_from(value % 10).expect("a digit");
        value /= 10;
        if value == 0 {
            break;
        }
    }
    if negative {
        start -= 1;
        buffer[start] = b'-';
    }
    start
}

/// Returns the `str` of the big integer of sign `negative` and magnitude `limbs`.
fn big(negative: bool, limbs: &[u64]) -> Str {
    let count = limbs.len();
    // Each chunk of 19 digits takes more than 63 bits, so a magnitude of `count` limbs
    // has at most `2 * count` chunks.
    let chunk_count = 2 * count;
    let quotient = alloc::allocate(count * 8);
    let chunks = alloc::allocate(chunk_count * 8);
    let text_length = chunk_count * CHUNK_DIGITS + 1;
    let text = alloc::allocate(text_length);
    // SAFETY: each area is what `allocate` gave for its length, and is freed below.
    let result = unsafe {
        let quotient = core::slice::from_raw_parts_mut(quotient, count);
        quotient.copy_from_slice(limbs);
        let chunks = core::slice::from_raw_parts_mut(chunks, chunk_count);
        let mut found = 0;
        while quotient.iter().any(|&limb| limb != 0) {
            let mut remainder = 0_u128;
            for limb in quotient.iter_mut().rev() {
                let current = (remainder << 64) | u128::from(*limb);
                *limb = u64::try_from(current / u128::from(CHUNK)).expect("a limb");
                remainder = current % u128::from(CHUNK);
            }
            chunks[found] = u64::try_from(remainder).expect("a chunk");
            found += 1;
        }
        let text = core::slice::from_raw_parts_mut(text.cast::<u8>(), text_length);
        let mut end = text_length;
        for (index, &chunk) in chunks[..found].iter().enumerate() {
            let last = index == found - 1;
            let start = digits(chunk, &mut text[..end], last && negative);
            let padded = end.saturating_sub(CHUNK_DIGITS);
            if !last {
                text[padded..start].fill(b'0');
            }
            end = if last { start } else { padded };
        }
        Str::from_ascii(&text[end..])
    };
    // SAFETY: each area is what `allocate` gave for its length, no longer read.
    unsafe {
        alloc::deallocate(quotient, count * 8);
        alloc::deallocate(chunks, chunk_count * 8);
        alloc::deallocate(text, text_length);
    }
    result
}
