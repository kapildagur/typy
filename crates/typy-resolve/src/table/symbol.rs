//! A name of a table, with what the table records of it and its scope.
//!
//! The facts are CPython's flags, which stay inside the crate: a symbol answers a question
//! for each, as the `Symbol` of Python's `symtable` module does (ADR-0035).

#[cfg(test)]
mod tests;

use super::{Flags, Scope};

/// A name as a table holds it, mangled, with the facts recorded of it in its block and the
/// scope it resolves to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Symbol {
    name: String,
    flags: Flags,
    scope: Scope,
}

impl Symbol {
    pub(crate) const fn new(name: String, flags: Flags, scope: Scope) -> Self {
        Self { name, flags, scope }
    }

    /// Returns the name, mangled where it is used inside a class, such as `_Account__balance`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the scope the name resolves to.
    #[must_use]
    pub const fn scope(&self) -> Scope {
        self.scope
    }

    /// Returns whether the block declares the name `global`.
    #[must_use]
    pub const fn is_declared_global(&self) -> bool {
        self.flags.contains(Flags::DEF_GLOBAL)
    }

    /// Returns whether the block binds the name other than as a parameter or by an import:
    /// a store or a deletion, a `def` or a `class`, a type parameter, the name of an
    /// `except` clause, a capture of a pattern, or an annotation of the name.
    #[must_use]
    pub const fn is_assigned(&self) -> bool {
        self.flags.contains(Flags::DEF_LOCAL)
    }

    /// Returns whether the name is a parameter of the block, an implicit one such as `.0`
    /// included.
    #[must_use]
    pub const fn is_parameter(&self) -> bool {
        self.flags.contains(Flags::DEF_PARAM)
    }

    /// Returns whether the block declares the name `nonlocal`.
    #[must_use]
    pub const fn is_nonlocal(&self) -> bool {
        self.flags.contains(Flags::DEF_NONLOCAL)
    }

    /// Returns whether the block reads the name.
    #[must_use]
    pub const fn is_referenced(&self) -> bool {
        self.flags.contains(Flags::USE)
    }

    /// Returns whether the name is a name of a class, or of a block that can see one,
    /// that a block inside it reads as a free variable.
    #[must_use]
    pub const fn is_free_in_class(&self) -> bool {
        self.flags.contains(Flags::DEF_FREE_CLASS)
    }

    /// Returns whether an import of the block binds the name.
    #[must_use]
    pub const fn is_imported(&self) -> bool {
        self.flags.contains(Flags::DEF_IMPORT)
    }

    /// Returns whether the block annotates the name, as `x: int` does.
    #[must_use]
    pub const fn is_annotated(&self) -> bool {
        self.flags.contains(Flags::DEF_ANNOT)
    }

    /// Returns whether the name is an iteration variable of a comprehension of the block.
    #[must_use]
    pub const fn is_comprehension_variable(&self) -> bool {
        self.flags.contains(Flags::DEF_COMP_ITER)
    }

    /// Returns whether the name is a type parameter of the block.
    #[must_use]
    pub const fn is_type_parameter(&self) -> bool {
        self.flags.contains(Flags::DEF_TYPE_PARAM)
    }

    /// Returns whether the name is a cell of a comprehension inlined into the block.
    #[must_use]
    pub const fn is_comprehension_cell(&self) -> bool {
        self.flags.contains(Flags::DEF_COMP_CELL)
    }
}
