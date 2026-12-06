//! How two `int` values order, for the comparisons the code generator cannot make on the
//! words alone: by sign first, then by magnitude, larger for a positive value and
//! smaller for a negative one.

#[cfg(test)]
mod tests;

use core::cmp::Ordering;

use super::view;

/// Returns how the `int` words `left` and `right` order, as C's `memcmp` does: below
/// zero when `left` is the smaller value, zero when they are equal, and above zero when
/// `left` is the larger. The code generator calls it when either word is a big integer.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_compare(left: u64, right: u64) -> i32 {
    let (left, right) = (view(&left), view(&right));
    let (a, b) = (left.magnitude.limbs(), right.magnitude.limbs());
    let ordering = match (left.negative, right.negative) {
        (false, true) => Ordering::Greater,
        (true, false) => Ordering::Less,
        (false, false) => magnitudes(a, b),
        (true, true) => magnitudes(b, a),
    };
    i32::from(ordering as i8)
}

/// Returns how two magnitudes compare, their high zero limbs ignored.
pub(super) fn magnitudes(a: &[u64], b: &[u64]) -> Ordering {
    let length = |limbs: &[u64]| {
        limbs
            .iter()
            .rposition(|&limb| limb != 0)
            .map_or(0, |last| last + 1)
    };
    let (a, b) = (&a[..length(a)], &b[..length(b)]);
    a.len()
        .cmp(&b.len())
        .then_with(|| a.iter().rev().cmp(b.iter().rev()))
}
