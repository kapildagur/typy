//! The text of an `int` in decimal, as `str()` writes it: a big one by dividing its
//! magnitude by 10^19 again and again, each remainder 19 digits. As CPython, `str()`
//! refuses more than 4,300 digits, as `sys.get_int_max_str_digits()` limits them by
//! default; a value of 14,286 bits or more has more, and is refused before it is
//! divided.

#![allow(
    unsafe_code,
    reason = "scratch areas of limbs and digits are allocated and freed"
)]

#[cfg(test)]
mod tests;

use super::Str;
use crate::alloc;
use crate::exception::raise;
use crate::int::{Magnitude, view};

/// The largest power of ten a limb holds, and its digits.
const CHUNK: u64 = 10_000_000_000_000_000_000;
const CHUNK_DIGITS: usize = 19;

/// The most digits `str()` writes of an `int`, not counting its sign.
const DIGIT_LIMIT: usize = 4300;

/// The fewest bits of a magnitude of more than 4,300 digits: 2^14285 has 4,301.
const LIMIT_BITS: usize = 14286;

/// Gives, in `result`, the `str` of the `int` `word`, a new reference the caller owns,
/// and returns whether it raised `ValueError` instead, for more than 4,300 digits.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_from_int(word: u64, result: &mut Str) -> bool {
    let value = view(&word);
    let limbs = value.magnitude.limbs();
    let top = limbs[limbs.len() - 1];
    let bits = limbs.len() * 64 - top.leading_zeros() as usize;
    let text = if bits < LIMIT_BITS {
        written(word, DIGIT_LIMIT)
    } else {
        None
    };
    let Some(text) = text else {
        raise(
            b"ValueError",
            b"Exceeds the limit (4300 digits) for integer string conversion; use \
              sys.set_int_max_str_digits() to increase the limit",
        );
        return true;
    };
    *result = text;
    false
}

/// Returns the `str` of the `int` `word`, every digit of it, which TyIR's deprecated
/// `StrFromInt` instruction calls.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_from_int_whole(word: u64) -> Str {
    written(word, usize::MAX).expect("no limit refuses a value")
}

/// Returns the `str` of the `int` `word`, or `None` when it has more than `limit`
/// digits, not counting its sign.
pub(crate) fn written(word: u64, limit: usize) -> Option<Str> {
    let value = view(&word);
    match value.magnitude {
        Magnitude::Small(magnitude) => {
            let mut buffer = [0_u8; 21];
            let start = digits(magnitude, &mut buffer, value.negative);
            Some(Str::from_ascii(&buffer[start..]))
        }
        Magnitude::Limbs(limbs) => big(value.negative, limbs, limit),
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

/// Returns the `str` of the big integer of sign `negative` and magnitude `limbs`, or
/// `None` when it has more than `limit` digits.
fn big(negative: bool, limbs: &[u64], limit: usize) -> Option<Str> {
    let count = limbs.len();
    // Each chunk of 19 digits takes more than 63 bits, so a magnitude of `count` limbs
    // has at most `2 * count` chunks.
    let chunk_count = 2 * count;
    let quotient = alloc::allocate(count * 8);
    let chunks = alloc::allocate(chunk_count * 8);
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
        let mut lead = [0_u8; 20];
        let lead_digits = lead.len() - digits(chunks[found - 1], &mut lead, false);
        let count = (found - 1) * CHUNK_DIGITS + lead_digits;
        (count <= limit).then(|| text(&chunks[..found], count, negative))
    };
    // SAFETY: each area is what `allocate` gave for its length, no longer read.
    unsafe {
        alloc::deallocate(quotient, count * 8);
        alloc::deallocate(chunks, chunk_count * 8);
    }
    result
}

/// Returns the `str` of `chunks`, 19 digits each, least significant first, of `count`
/// digits in all, after a `-` when `negative`: each chunk but the last padded with
/// zeros.
fn text(chunks: &[u64], count: usize, negative: bool) -> Str {
    Str::filled(
        count + usize::from(negative),
        count + usize::from(negative),
        true,
        |into| {
            let mut end = into.len();
            for (index, &chunk) in chunks.iter().enumerate() {
                let last = index == chunks.len() - 1;
                let start = digits(chunk, &mut into[..end], last && negative);
                if !last {
                    let padded = end - CHUNK_DIGITS;
                    into[padded..start].fill(b'0');
                    end = padded;
                }
            }
        },
    )
}
