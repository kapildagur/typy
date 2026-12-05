//! The identities of the types and the classes of a `TypeTable`, small numbers that are
//! cheap to copy and compare.

/// A type of a `TypeTable`: two types are one type exactly when their ids are equal, as
/// the table interns each type once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId(pub(crate) u32);

/// A class of a `TypeTable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClassId(pub(crate) u32);

/// Returns `index` as the number of an id, as a table holds fewer than 2^32 entries.
pub(crate) fn number(index: usize) -> u32 {
    u32::try_from(index).expect("a table holds fewer than 2^32 types and classes")
}
