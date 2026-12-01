//! What the first pass records of a name: CPython's `DEF_` flags and `USE`.

#[cfg(test)]
mod tests;

use std::fmt;
use std::ops::{BitOr, BitOrAssign};

/// The facts a table records of a name, CPython's flags with CPython's names and values:
/// how the name is bound, declared or used in its block.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Flags(u32);

impl Flags {
    /// `global x` in the block.
    pub const DEF_GLOBAL: Self = Self(1);
    /// A store or a deletion of the name, a `def` or a `class` of it, and the other
    /// bindings of the block.
    pub const DEF_LOCAL: Self = Self(1 << 1);
    /// A parameter of the block.
    pub const DEF_PARAM: Self = Self(1 << 2);
    /// `nonlocal x` in the block.
    pub const DEF_NONLOCAL: Self = Self(1 << 3);
    /// A load of the name.
    pub const USE: Self = Self(1 << 4);
    /// A name of a class, or of a block that can see one, that a block inside it reads as a
    /// free variable.
    pub const DEF_FREE_CLASS: Self = Self(1 << 6);
    /// A binding by an import.
    pub const DEF_IMPORT: Self = Self(1 << 7);
    /// An annotation of the name, `x: int`.
    pub const DEF_ANNOT: Self = Self(1 << 8);
    /// An iteration variable of a comprehension.
    pub const DEF_COMP_ITER: Self = Self(1 << 9);
    /// A type parameter.
    pub const DEF_TYPE_PARAM: Self = Self(1 << 10);
    /// A cell of a comprehension inlined into the block.
    pub const DEF_COMP_CELL: Self = Self(1 << 11);
    /// Any binding: `DEF_LOCAL`, `DEF_PARAM` or `DEF_IMPORT`.
    pub const DEF_BOUND: Self = Self(Self::DEF_LOCAL.0 | Self::DEF_PARAM.0 | Self::DEF_IMPORT.0);

    /// Each flag with its name, in the order of its bit.
    const NAMES: [(Self, &'static str); 11] = [
        (Self::DEF_GLOBAL, "DEF_GLOBAL"),
        (Self::DEF_LOCAL, "DEF_LOCAL"),
        (Self::DEF_PARAM, "DEF_PARAM"),
        (Self::DEF_NONLOCAL, "DEF_NONLOCAL"),
        (Self::USE, "USE"),
        (Self::DEF_FREE_CLASS, "DEF_FREE_CLASS"),
        (Self::DEF_IMPORT, "DEF_IMPORT"),
        (Self::DEF_ANNOT, "DEF_ANNOT"),
        (Self::DEF_COMP_ITER, "DEF_COMP_ITER"),
        (Self::DEF_TYPE_PARAM, "DEF_TYPE_PARAM"),
        (Self::DEF_COMP_CELL, "DEF_COMP_CELL"),
    ];

    /// Returns no flag at all.
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Returns the flags as the bits of CPython's flag word.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Returns whether no flag is set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns whether every flag of `flags` is set.
    #[must_use]
    pub const fn contains(self, flags: Self) -> bool {
        self.0 & flags.0 == flags.0
    }

    /// Returns whether any flag of `flags` is set, as CPython tests `flags & DEF_BOUND`.
    #[must_use]
    pub const fn intersects(self, flags: Self) -> bool {
        self.0 & flags.0 != 0
    }

    /// Returns the flags of both.
    #[must_use]
    pub const fn union(self, flags: Self) -> Self {
        Self(self.0 | flags.0)
    }

    /// Returns the names of the flags set, CPython's, in the order of their bits.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Self::NAMES
            .into_iter()
            .filter(move |&(flag, _)| self.contains(flag))
            .map(|(_, name)| name)
    }
}

impl BitOr for Flags {
    type Output = Self;

    fn bitor(self, flags: Self) -> Self {
        self.union(flags)
    }
}

impl BitOrAssign for Flags {
    fn bitor_assign(&mut self, flags: Self) {
        *self = self.union(flags);
    }
}

/// Writes the names of the flags set, joined by `|`, or `-` for none.
impl fmt::Display for Flags {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return formatter.write_str("-");
        }
        let names: Vec<&str> = self.names().collect();
        formatter.write_str(&names.join("|"))
    }
}

impl fmt::Debug for Flags {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Flags({self})")
    }
}
