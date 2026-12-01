//! A name of a table, with what the table records of it and its scope.

#[cfg(test)]
mod tests;

use super::{Flags, Scope};

/// A name as a table holds it, mangled, with the facts recorded of it and the scope it
/// resolves to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Symbol {
    name: String,
    flags: Flags,
    scope: Scope,
}

impl Symbol {
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a table is built only by the tests so far, which the lint does not count"
        )
    )]
    pub(crate) const fn new(name: String, flags: Flags, scope: Scope) -> Self {
        Self { name, flags, scope }
    }

    /// Returns the name, mangled where it is used inside a class, such as `_Account__balance`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the facts the table records of the name.
    #[must_use]
    pub const fn flags(&self) -> Flags {
        self.flags
    }

    /// Returns the scope the name resolves to.
    #[must_use]
    pub const fn scope(&self) -> Scope {
        self.scope
    }
}
