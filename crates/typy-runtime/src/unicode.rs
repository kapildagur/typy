//! The Unicode properties of code points, as CPython 3.15 gives them, read from tables
//! generated from its data (ADR-0052).

mod tables;

#[cfg(test)]
mod tests;

use core::cmp::Ordering;

/// Returns whether `code_point` is printable, as `str.isprintable` says, so `repr()`
/// writes it as it is: an ASCII code point from the space to the tilde, or a non-ASCII
/// one in a range of the table.
pub(crate) fn printable(code_point: u32) -> bool {
    if code_point < 0x80 {
        return (0x20..0x7F).contains(&code_point);
    }
    tables::PRINTABLE
        .binary_search_by(|&(low, high)| {
            if high < code_point {
                Ordering::Less
            } else if low > code_point {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}
