//! The bitwise operations of `int` values the code generator cannot do inline: `&`, `|`
//! and `^`, on the infinite two's complement form Python gives a negative value (LR 6.8).
//! Each operand is read in that form one limb wider than the longer operand, which holds
//! every result's sign; a negative result is turned back into its magnitude.

#[cfg(test)]
mod tests;

use super::arith::add;
use super::scratch::build;
use super::{inline, view};

/// A bitwise operation.
#[derive(Clone, Copy)]
enum Bitwise {
    And,
    Or,
    Xor,
}

impl Bitwise {
    /// Returns the operation on two limbs, or on two signs, true for a negative value.
    const fn apply(self, left: u64, right: u64) -> u64 {
        match self {
            Self::And => left & right,
            Self::Or => left | right,
            Self::Xor => left ^ right,
        }
    }
}

/// Returns `left & right` of two `int` words, which the code generator calls when either
/// is a big integer.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_and(left: u64, right: u64) -> u64 {
    bitwise(Bitwise::And, left, right)
}

/// Returns `left | right` of two `int` words, which the code generator calls when either
/// is a big integer.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_or(left: u64, right: u64) -> u64 {
    bitwise(Bitwise::Or, left, right)
}

/// Returns `left ^ right` of two `int` words, which the code generator calls when either
/// is a big integer.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_xor(left: u64, right: u64) -> u64 {
    bitwise(Bitwise::Xor, left, right)
}

/// Returns `~word` of an `int` word, which the code generator calls when it is a big
/// integer: `-word - 1`, the negation plus -1, as two's complement defines it.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_int_invert(word: u64) -> u64 {
    let mut negated = view(&word);
    negated.negative = !negated.negative;
    let minus_one = inline(-1);
    add(&negated, &view(&minus_one))
}

/// Returns the word of `operation` on two `int` words. The sign of the result is the
/// operation on the signs, as the limbs above both operands are all ones for a negative
/// value and all zeros otherwise.
fn bitwise(operation: Bitwise, left: u64, right: u64) -> u64 {
    let (left, right) = (view(&left), view(&right));
    let (a, b) = (left.magnitude.limbs(), right.magnitude.limbs());
    let sign = operation.apply(u64::from(left.negative), u64::from(right.negative));
    let negative = sign == 1;
    build(a.len().max(b.len()) + 1, negative, &|scratch| {
        let (mut carry_a, mut carry_b) = (true, true);
        for (index, limb) in scratch.iter_mut().enumerate() {
            let x = complemented(a, left.negative, index, &mut carry_a);
            let y = complemented(b, right.negative, index, &mut carry_b);
            *limb = operation.apply(x, y);
        }
        if negative {
            let mut carry = true;
            for limb in scratch.iter_mut() {
                *limb = negated(*limb, &mut carry);
            }
        }
    })
}

/// Returns limb `index` of the two's complement form of `magnitude`, negated when
/// `negative`, with `carry` the carry of the negation from the limb before, true at the
/// first.
fn complemented(magnitude: &[u64], negative: bool, index: usize, carry: &mut bool) -> u64 {
    let limb = magnitude.get(index).copied().unwrap_or(0);
    if negative { negated(limb, carry) } else { limb }
}

/// Returns a limb of a negation, which inverts each limb and adds one at the first:
/// `limb` inverted plus `carry`, which becomes the carry into the next limb.
fn negated(limb: u64, carry: &mut bool) -> u64 {
    let (value, overflow) = (!limb).overflowing_add(u64::from(*carry));
    *carry = overflow;
    value
}
