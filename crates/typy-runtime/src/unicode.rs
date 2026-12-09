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
    within(tables::PRINTABLE, code_point)
}

/// Returns whether `code_point` is white space, as `str.isspace` says: the ASCII tab,
/// line feed, vertical tab, form feed, carriage return, the four separators from
/// `\x1c` to `\x1f` and the space, or a non-ASCII one in a range of the table.
pub(crate) fn space(code_point: u32) -> bool {
    if code_point < 0x80 {
        return matches!(code_point, 0x09..=0x0D | 0x1C..=0x20);
    }
    within(tables::SPACE, code_point)
}

/// Returns the value of `code_point` when it is a decimal digit, as `str.isdecimal`
/// says: an ASCII digit, or a non-ASCII one, whose value is its distance from the zero
/// of its run of ten.
pub(crate) fn decimal(code_point: u32) -> Option<u32> {
    if code_point < 0x80 {
        return (u32::from(b'0')..=u32::from(b'9'))
            .contains(&code_point)
            .then(|| code_point - u32::from(b'0'));
    }
    let after = tables::DIGIT_ZEROS.partition_point(|&zero| zero <= code_point);
    let zero = tables::DIGIT_ZEROS[after.checked_sub(1)?];
    Some(code_point - zero).filter(|&value| value < 10)
}

/// Returns whether `code_point` is in one of the inclusive ranges of `table`, which are
/// in order and apart.
fn within(table: &[(u32, u32)], code_point: u32) -> bool {
    table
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
