//! The kinds of block CPython's symbol table makes a table of.

#[cfg(test)]
mod tests;

/// The kind of a table: the block of code it is the table of, as CPython's
/// `SymbolTableType` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TableKind {
    /// The module, whose table CPython names `top`.
    Module,
    /// The body of a class.
    Class,
    /// A function, a lambda, a comprehension or a generator expression.
    Function,
    /// An annotation scope, `__annotate__`: the annotations of a function, or those of
    /// the annotated assignments of a module or a class.
    Annotation,
    /// The value of a `type` statement.
    TypeAlias,
    /// The type parameter list of a generic function, class or `type` statement.
    TypeParameters,
    /// One bound, constraint tuple or default of a type parameter.
    TypeVariable,
}

impl TableKind {
    /// Returns CPython's name of the kind, such as `TYPE_PARAMETERS`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Module => "MODULE",
            Self::Class => "CLASS",
            Self::Function => "FUNCTION",
            Self::Annotation => "ANNOTATION",
            Self::TypeAlias => "TYPE_ALIAS",
            Self::TypeParameters => "TYPE_PARAMETERS",
            Self::TypeVariable => "TYPE_VARIABLE",
        }
    }

    /// Returns whether a block of the kind is function-like, as every kind but the module
    /// and a class is: its names are visible to the blocks inside it, and its cells are
    /// found.
    #[must_use]
    pub const fn is_function_like(self) -> bool {
        !matches!(self, Self::Module | Self::Class)
    }
}
