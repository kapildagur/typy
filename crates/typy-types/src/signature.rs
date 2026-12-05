//! The signature of a function or a method: its parameters, each with its kind, its type
//! and whether it has a default, and the type it returns.

use crate::ids::TypeId;

/// How an argument reaches a parameter, as Python's parameters are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ParameterKind {
    /// Before a `/`: given by position only.
    PositionalOnly,
    /// Given by position or by name.
    PositionalOrKeyword,
    /// `*args`: every positional argument left over.
    VarPositional,
    /// After a `*` or a `*args`: given by name only.
    KeywordOnly,
}

/// A parameter of a signature.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Parameter {
    name: String,
    kind: ParameterKind,
    ty: TypeId,
    has_default: bool,
}

impl Parameter {
    /// Returns a parameter named `name` of `kind` and type `ty`, with a default when
    /// `has_default`. The type of `*args` is that of each argument it takes.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        kind: ParameterKind,
        ty: TypeId,
        has_default: bool,
    ) -> Self {
        Self {
            name: name.into(),
            kind,
            ty,
            has_default,
        }
    }

    /// Returns the parameter's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns how an argument reaches the parameter.
    #[must_use]
    pub const fn kind(&self) -> ParameterKind {
        self.kind
    }

    /// Returns the parameter's type.
    #[must_use]
    pub const fn ty(&self) -> TypeId {
        self.ty
    }

    /// Returns whether the parameter has a default, so a call may leave it out.
    #[must_use]
    pub const fn has_default(&self) -> bool {
        self.has_default
    }
}

/// The parameters of a function, in order, and the type it returns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Signature {
    parameters: Vec<Parameter>,
    returns: TypeId,
}

impl Signature {
    /// Returns the signature of `parameters` that returns `returns`.
    #[must_use]
    pub const fn new(parameters: Vec<Parameter>, returns: TypeId) -> Self {
        Self {
            parameters,
            returns,
        }
    }

    /// Returns the parameters, in order.
    #[must_use]
    pub fn parameters(&self) -> &[Parameter] {
        &self.parameters
    }

    /// Returns the type the function returns.
    #[must_use]
    pub const fn returns(&self) -> TypeId {
        self.returns
    }
}
