//! The typed tree, the checker's output and the only input of the middle phases
//! (ADR-0038): each expression with its type, each operator as the method it calls, and
//! each call with its arguments matched to parameters.

mod dump;
#[cfg(test)]
mod tests;

use std::ops::Range;

use typy_lexer::Integer;
use typy_types::{ClassId, TypeId, TypeTable};

// The enums of the typed tree are exhaustive, so a node a release adds fails to compile
// wherever a later phase does not handle it yet.

/// A checked module: its variables, its statements and the table of the types they use.
#[derive(Debug, Clone)]
pub struct TypedModule {
    pub(crate) types: TypeTable,
    pub(crate) variables: Vec<Variable>,
    pub(crate) body: Vec<Stmt>,
}

impl TypedModule {
    /// Returns the table of the types the module's expressions have.
    #[must_use]
    pub const fn types(&self) -> &TypeTable {
        &self.types
    }

    /// Returns the module's variables, in the order of their first binding, which a
    /// `Global` names by its index.
    #[must_use]
    pub fn variables(&self) -> &[Variable] {
        &self.variables
    }

    /// Returns the module's statements, in order.
    #[must_use]
    pub fn body(&self) -> &[Stmt] {
        &self.body
    }

    /// Returns the text `typy build --emit=typed-ast` writes: one node a line, indented two
    /// spaces a level, its kind, its fields and its type after ` : ` (CLI-04).
    #[must_use]
    pub fn dump(&self) -> String {
        dump::dump(self)
    }
}

/// A module variable: its name and the type its first binding fixed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variable {
    pub(crate) name: String,
    pub(crate) ty: TypeId,
}

impl Variable {
    /// Returns the variable's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the variable's type.
    #[must_use]
    pub const fn ty(&self) -> TypeId {
        self.ty
    }
}

/// A statement.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// An expression evaluated for its effect, such as a call of `print`.
    Expr(Expr),
    /// An assignment: the value evaluated, then bound to each target in order, as
    /// `a = b = value` binds `a`, then `b`. An augmented assignment, such as `a += 1`, is
    /// the assignment of `a + 1`, as the built-in classes define no `__iadd__`.
    Assign {
        /// The module variables bound, by their index.
        targets: Vec<usize>,
        /// The value.
        value: Expr,
    },
}

/// An expression, with its type and the bytes of the source it was written in.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub(crate) kind: ExprKind,
    pub(crate) ty: TypeId,
    pub(crate) span: Range<u32>,
}

impl Expr {
    /// Returns what the expression does.
    #[must_use]
    pub const fn kind(&self) -> &ExprKind {
        &self.kind
    }

    /// Returns the expression's type.
    #[must_use]
    pub const fn ty(&self) -> TypeId {
        self.ty
    }

    /// Returns the bytes of the source the expression was written in.
    #[must_use]
    pub fn span(&self) -> Range<u32> {
        self.span.clone()
    }
}

/// What an expression does.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// A constant.
    Constant(Constant),
    /// A read of a module variable, by its index, which the module has assigned.
    Global(usize),
    /// A binary operator, as the method it calls: the left operand is evaluated first,
    /// then the right, then the method is called on the left with the right, or, when
    /// `reflected`, on the right with the left.
    BinaryOp {
        /// The method called.
        method: MethodRef,
        /// Whether the method is the right operand's reflected one, such as `__radd__`.
        reflected: bool,
        /// The left operand.
        left: Box<Expr>,
        /// The right operand.
        right: Box<Expr>,
    },
    /// A call of a function.
    Call {
        /// The function called.
        callee: Callee,
        /// The arguments, in the order they are evaluated.
        arguments: Vec<Expr>,
        /// For each parameter of the signature, in order, what fills it.
        fills: Vec<Fill>,
    },
}

/// A constant of the program.
#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    /// An `int` of any size.
    Int(Integer),
}

/// A method of a class: the class that defines it, its name, and which of its overloads
/// a call takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodRef {
    /// The class that defines the method.
    pub class: ClassId,
    /// The method's name, such as `__add__`.
    pub name: String,
    /// The index of the overload, from 0.
    pub overload: usize,
}

/// A function a call calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callee {
    /// A built-in function by its name, with the index of the overload the call takes.
    Builtin {
        /// The function's name, such as `print`.
        name: String,
        /// The index of the overload, from 0.
        overload: usize,
    },
}

/// What fills a parameter of a call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fill {
    /// The argument of this index.
    Argument(usize),
    /// The arguments of these indexes, which a `*args` parameter takes, in order.
    Arguments(Vec<usize>),
    /// The parameter's default.
    Default,
}

impl Fill {
    /// Returns the indexes of the arguments that fill the parameter: one, any number for
    /// `*args`, or none for a default.
    #[must_use]
    pub fn indexes(&self) -> &[usize] {
        match self {
            Self::Argument(index) => std::slice::from_ref(index),
            Self::Arguments(indexes) => indexes,
            Self::Default => &[],
        }
    }
}
