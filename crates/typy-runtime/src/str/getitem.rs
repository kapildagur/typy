//! `text[index]` of a `str` and an `int`: the code point at the index, counted from the
//! start, or from the end for a negative index, as a `str` of one. An index outside the
//! text raises `IndexError: string index out of range`, and one CPython cannot hold in a
//! machine word, `IndexError: cannot fit 'int' into an index-sized integer`. A text of
//! ASCII finds its code point by its byte; any other walks its code points.

#[cfg(test)]
mod tests;

use super::Str;
use crate::exception::raise;
use crate::int::view;

/// Gives, in `result`, `text[index]`, a `str` of one code point, and returns whether it
/// raised instead.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_getitem(text: Str, index: u64, result: &mut Str) -> bool {
    let index = view(&index);
    // CPython holds an index in a signed word, from -2^63 to 2^63 - 1.
    let Some(offset) = (match index.magnitude.limbs() {
        &[magnitude] if magnitude < 1 << 63 || (index.negative && magnitude == 1 << 63) => {
            usize::try_from(magnitude).ok()
        }
        _ => None,
    }) else {
        raise(
            b"IndexError",
            b"cannot fit 'int' into an index-sized integer",
        );
        return true;
    };
    let characters = text.characters();
    let position = if index.negative {
        characters.checked_sub(offset)
    } else {
        Some(offset).filter(|&offset| offset < characters)
    };
    let Some(position) = position else {
        raise(b"IndexError", b"string index out of range");
        return true;
    };
    let bytes = text.bytes();
    if text.is_ascii() {
        *result = Str::of(&bytes[position..=position], 1, true);
        return false;
    }
    let mut starts = bytes
        .iter()
        .enumerate()
        .filter(|&(_, &byte)| byte & 0xC0 != 0x80)
        .map(|(start, _)| start)
        .skip(position);
    let start = starts
        .next()
        .expect("the position is below the count of code points");
    let end = starts.next().unwrap_or(bytes.len());
    let code_point = &bytes[start..end];
    *result = Str::of(code_point, 1, code_point.is_ascii());
    false
}
