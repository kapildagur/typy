//! The typed tree, the checker's output and the only input of the middle phases
//! (ADR-0038): each expression with its type, each operator as the method it calls, and
//! each call with its arguments matched to parameters.

mod dump;
#[cfg(test)]
mod tests;

use std::ops::Range;

use typy_lexer::{Integer, Text};
use typy_types::{ClassId, TypeId, TypeTable};

// The enums of the typed tree are exhaustive, so a node a release adds fails to compile
// wherever a later phase does not handle it yet.

/// A checked module: its variables, its functions, its statements and the table of the
/// types they use.
#[derive(Debug, Clone)]
pub struct TypedModule {
    pub(crate) types: TypeTable,
    pub(crate) variables: Vec<Variable>,
    pub(crate) functions: Vec<Function>,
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

    /// Returns the module's functions, in the order of their `def`, which a call names by
    /// its index.
    #[must_use]
    pub fn functions(&self) -> &[Function] {
        &self.functions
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

/// A function of the module: its name, its parameters, which are its first locals, its
/// other locals, the type it returns and its body.
#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub(crate) name: String,
    pub(crate) parameters: usize,
    pub(crate) defaults: Vec<Option<Expr>>,
    pub(crate) locals: Vec<Variable>,
    pub(crate) returns: TypeId,
    pub(crate) body: Vec<Stmt>,
}

impl Function {
    /// Returns the function's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the function's parameters, in order, which are its first locals.
    #[must_use]
    pub fn parameters(&self) -> &[Variable] {
        &self.locals[..self.parameters]
    }

    /// Returns the default of the parameter of the index `parameter`, a constant, or
    /// `None` when it has none (EXP-16).
    #[must_use]
    pub fn default(&self, parameter: usize) -> Option<&Expr> {
        self.defaults.get(parameter).and_then(Option::as_ref)
    }

    /// Returns the function's locals, its parameters first, which a `Local` names by its
    /// index.
    #[must_use]
    pub fn locals(&self) -> &[Variable] {
        &self.locals
    }

    /// Returns the type the function returns.
    #[must_use]
    pub const fn returns(&self) -> TypeId {
        self.returns
    }

    /// Returns the function's statements, in order.
    #[must_use]
    pub fn body(&self) -> &[Stmt] {
        &self.body
    }
}

/// A variable an assignment binds: a module variable or a local of the function, by its
/// index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Target {
    /// A module variable.
    Global(usize),
    /// A local of the function.
    Local(usize),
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
        /// The variables bound.
        targets: Vec<Target>,
        /// The value.
        value: Expr,
    },
    /// The end of a function, with its result, or none for `return` alone, which returns
    /// `None`.
    Return(Option<Expr>),
    /// `while test: body else: orelse`: the test, a `bool`, before each run of the body;
    /// the `else` runs when the test turns false, and not after a `break`.
    While {
        /// The test, read for its truth.
        test: Expr,
        /// The statements run while the test is true.
        body: Vec<Stmt>,
        /// The statements run when it turns false.
        orelse: Vec<Stmt>,
    },
    /// `for target in range(start, stop, step): body else: orelse`: the arguments of
    /// `range` evaluated once, in order, then the body run with the target bound to each
    /// `int` from the start up to the stop, which it never reaches, by the step; the
    /// `else` runs when the range is used up, and not after a `break`.
    ForRange {
        /// The variable bound to each value.
        target: Target,
        /// The first value, or none for 0.
        start: Option<Box<Expr>>,
        /// The bound the values approach and never reach.
        stop: Box<Expr>,
        /// The step, or none for 1: the values go up towards the stop for a positive
        /// step, down for a negative one, and a step of zero raises `ValueError`.
        step: Option<Box<Expr>>,
        /// The bytes of the source the call of `range` is written in, where its
        /// `ValueError` is raised.
        call: Range<u32>,
        /// The statements run for each value.
        body: Vec<Stmt>,
        /// The statements run when the range is used up.
        orelse: Vec<Stmt>,
    },
    /// `break`: the end of the loop around it, without its `else`.
    Break,
    /// `continue`: the end of this run of the body of the loop around it.
    Continue,
    /// `if test: body else: orelse`: the test, a `bool`, then one branch; an `elif` is an
    /// `if` alone in `orelse`, which is empty when there is no `else`.
    If {
        /// The test, read for its truth.
        test: Expr,
        /// The statements run when the test is true.
        body: Vec<Stmt>,
        /// The statements run when it is false.
        orelse: Vec<Stmt>,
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
    /// A read of a local of the function, by its index, which the function has assigned.
    Local(usize),
    /// A binary operator or a comparison of two operands, as the method it calls: the
    /// left operand is evaluated first, then the right, then the method is called on the
    /// left with the right, or, when `reflected`, on the right with the left.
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
    /// A chain of comparisons, `a < b < c`: each comparison of two neighbouring operands
    /// in turn, each operand evaluated once, as late as its first comparison, until a
    /// comparison is false, which is the result; else the last comparison is. The
    /// comparisons of the built-ins give a `bool`.
    Chain {
        /// The operands, in order.
        operands: Vec<Expr>,
        /// For each pair of neighbours, how they are compared.
        links: Vec<Link>,
    },
    /// A unary operator, as the method it calls on its operand, such as `int.__neg__`
    /// for `-x`.
    UnaryOp {
        /// The method called.
        method: MethodRef,
        /// The operand.
        operand: Box<Expr>,
    },
    /// `a and b` or `a or b`: each value in turn, whose truth decides whether it is the
    /// result, as a false one is for `and` and a true one for `or`; the last value is the
    /// result when none decides. The values share the expression's type.
    BoolOp {
        /// Whether the operation is `and`, else `or`.
        and: bool,
        /// The values, in order.
        values: Vec<Expr>,
        /// The `__bool__` that tests each value, or none for values that are `bool`.
        truth: Option<MethodRef>,
    },
    /// `body if test else orelse`: the test, a `bool`, then the one value it chooses.
    IfExp {
        /// The test, read for its truth.
        test: Box<Expr>,
        /// The value when the test is true.
        body: Box<Expr>,
        /// The value when it is false.
        orelse: Box<Expr>,
    },
    /// `not`: the other `bool` than its operand, whose truth the operand reads.
    Not(Box<Expr>),
    /// The truth of a value that is not a `bool`, as the `__bool__` its class finds gives
    /// it, such as `int.__bool__` for `if count:`.
    Truth {
        /// The method called.
        method: MethodRef,
        /// The value.
        operand: Box<Expr>,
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
    /// `True` or `False`.
    Bool(bool),
    /// A `float`, as the lexer rounds its literal.
    Float(f64),
    /// A `str`, its code points in generalized UTF-8, lone surrogates included.
    Str(Text),
    /// `None`.
    None,
}

/// How a chain compares two neighbouring operands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// A method called, and whether it is the right operand's reflected one.
    Method(MethodRef, bool),
    /// `is`, or `is not` when `negated`: whether the two are one object, which no
    /// method decides (EXP-30).
    Identity {
        /// Whether the link is `is not`.
        negated: bool,
    },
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
    /// A function of the module, by its index.
    Function(usize),
    /// A built-in class called to make a value, as the overload of its `__new__` the call
    /// takes, such as `int.__new__` for `int(7)`, whose parameter `cls` the class fills.
    New(MethodRef),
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
