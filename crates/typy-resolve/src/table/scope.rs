//! Where a name lives, the scope CPython's analysis gives each name of a table.

#[cfg(test)]
mod tests;

/// The scope of a name in a table, as CPython's analysis gives it. There is no class scope:
/// a name a class body binds is `Local` in the class's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scope {
    /// A name the block binds, a variable of its own.
    Local,
    /// A name the block declares `global`.
    GlobalExplicit,
    /// A name the block reads and nothing around it binds: a global or a builtin.
    GlobalImplicit,
    /// A name a function-like block around the block binds.
    Free,
    /// A name of the block that a block inside it reads as a free variable.
    Cell,
}

impl Scope {
    /// Returns CPython's name of the scope, such as `GLOBAL_IMPLICIT`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Local => "LOCAL",
            Self::GlobalExplicit => "GLOBAL_EXPLICIT",
            Self::GlobalImplicit => "GLOBAL_IMPLICIT",
            Self::Free => "FREE",
            Self::Cell => "CELL",
        }
    }
}
