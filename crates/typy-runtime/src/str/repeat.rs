//! `*` of a `str` and an `int`, in either order: the text repeated, as CPython repeats
//! it. A count of zero or less gives the empty text, and one the text itself with a new
//! reference. A count CPython cannot hold in a machine word raises `OverflowError:
//! cannot fit 'int' into an index-sized integer`; a result of more code points than a
//! word counts, `OverflowError: repeated string is too long`; and one memory cannot hold,
//! `MemoryError`.

#[cfg(test)]
mod tests;

use super::{Str, typy_str_retain};
use crate::exception::raise;
use crate::int::view;

/// The most code points a text may have, as CPython counts its length in a signed word.
const MOST: u64 = i64::MAX as u64;

/// Gives, in `result`, `text * count`, a new reference the caller owns, and returns
/// whether it raised instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_repeat(text: Str, count: u64, result: &mut Str) -> bool {
    let count = view(&count);
    let limbs = count.magnitude.limbs();
    let fits = match limbs {
        [magnitude] => *magnitude <= MOST || (count.negative && *magnitude == MOST + 1),
        _ => false,
    };
    if !fits {
        raise(
            b"OverflowError",
            b"cannot fit 'int' into an index-sized integer",
        );
        return true;
    }
    let bytes = text.bytes();
    let times = limbs[0];
    if count.negative || times == 0 || bytes.is_empty() {
        *result = Str::of(b"", 0, true);
        return false;
    }
    if times == 1 {
        typy_str_retain(text);
        *result = text;
        return false;
    }
    let characters = text.characters() as u64;
    if characters > MOST / times {
        raise(b"OverflowError", b"repeated string is too long");
        return true;
    }
    // A text holds at most `isize::MAX` bytes, as any allocation does.
    let length = (bytes.len() as u64)
        .checked_mul(times)
        .filter(|&length| length <= MOST)
        .and_then(|length| usize::try_from(length).ok());
    let repeated = length.and_then(|length| {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the code points are fewer than the bytes, whose count fits a usize"
        )]
        let characters = (characters * times) as usize;
        Str::try_filled(length, characters, text.is_ascii(), |into| {
            for chunk in into.chunks_exact_mut(bytes.len()) {
                chunk.copy_from_slice(bytes);
            }
        })
    });
    let Some(repeated) = repeated else {
        raise(b"MemoryError", b"");
        return true;
    };
    *result = repeated;
    false
}
