//! `+` of two `str` values: a new text of both, or one of them itself with a new
//! reference when the other is empty, as CPython gives it back.

#[cfg(test)]
mod tests;

use super::{Str, typy_str_retain};

/// Returns `left + right`, a new reference the caller owns.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_concat(left: Str, right: Str) -> Str {
    let (a, b) = (left.bytes(), right.bytes());
    if b.is_empty() {
        typy_str_retain(left);
        return left;
    }
    if a.is_empty() {
        typy_str_retain(right);
        return right;
    }
    let characters = left.characters() + right.characters();
    let ascii = left.is_ascii() && right.is_ascii();
    Str::filled(a.len() + b.len(), characters, ascii, |joined| {
        joined[..a.len()].copy_from_slice(a);
        joined[a.len()..].copy_from_slice(b);
    })
}
