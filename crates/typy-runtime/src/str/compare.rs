//! The order of two `str` values: by their code points, which the order of their bytes
//! in generalized UTF-8 is, a surrogate's three bytes included (ADR-0043).

#[cfg(test)]
mod tests;

use core::cmp::Ordering;
use core::ffi::c_int;

use super::Str;

/// Returns how `left` orders against `right`: below, at or above zero, as `memcmp`
/// returns it, which the code generator compares with zero for each comparison.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_compare(left: Str, right: Str) -> c_int {
    match left.bytes().cmp(right.bytes()) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
