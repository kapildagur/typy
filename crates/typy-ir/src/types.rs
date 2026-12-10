//! The values of TyIR and their types, each type a representation the runtime lays out
//! (ADR-0036).

use std::fmt;

/// A value of a function, defined once, numbered in the order the builder adds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Value(pub(crate) u32);

/// Writes the value as the text form names it, such as `%3`.
impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "%{}", self.0)
    }
}

/// A block of a function, numbered in the order the builder adds it; the first, `b0`, is
/// the function's entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockId(pub(crate) u32);

impl BlockId {
    /// Returns the block's index among the function's blocks, from 0 for the entry.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Writes the block as the text form names it, such as `b1`.
impl fmt::Display for BlockId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "b{}", self.0)
    }
}

/// The type of a TyIR value, as the runtime lays it out.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ty {
    /// A Python `int`: inline when it fits in 63 bits, else a reference to its limbs.
    Int,
    /// A `str` of 16 bytes: its text inline, or a reference to its text on the heap.
    Str,
    /// A `bool`: `True` or `False`.
    Bool,
    /// A `float`: an IEEE 754 double.
    Float,
    /// `None`, which takes no storage, the result of a function that returns no value.
    None,
}

/// Writes the type as the text form names it, such as `Int`.
impl fmt::Display for Ty {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Int => "Int",
            Self::Str => "Str",
            Self::Bool => "Bool",
            Self::Float => "Float",
            Self::None => "None",
        })
    }
}
