//! The instructions of TyIR, each of which defines at most one value, the terminators
//! that end a block, and the functions of the runtime an instruction calls.

// The enums of TyIR are exhaustive, so an instruction a release adds fails to compile
// wherever the code generator does not handle it yet.

use typy_lexer::{Integer, Text};

use crate::types::{BlockId, Ty, Value};

/// An operation that cannot raise, inside a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    /// `const.int`: an `int` constant, never freed.
    ConstInt {
        /// The value defined.
        result: Value,
        /// The constant.
        value: Integer,
    },
    /// `const.str`: a `str` constant, never freed.
    ConstStr {
        /// The value defined.
        result: Value,
        /// The text, as generalized UTF-8, which may hold lone surrogates (ADR-0043).
        text: Text,
    },
    /// `const.bool`: `True` or `False`.
    ConstBool {
        /// The value defined.
        result: Value,
        /// The constant.
        value: bool,
    },
    /// `int.OPERATION`: an operation on two `int` values that cannot raise, such as
    /// `int.add`, whose result, a new reference the frame owns, may be a big one it
    /// allocates.
    IntBinary {
        /// The operation.
        operation: IntBinaryOperation,
        /// The value defined.
        result: Value,
        /// The left operand.
        left: Value,
        /// The right operand.
        right: Value,
    },
    /// `int.OPERATION`: an operation on one `int` value that cannot raise, such as
    /// `int.neg`, whose result may be a big one it allocates.
    IntUnary {
        /// The operation.
        operation: IntUnaryOperation,
        /// The value defined.
        result: Value,
        /// The operand.
        operand: Value,
    },
    /// `int.COMPARISON`: a comparison of two `int` values, such as `int.lt`, which gives
    /// a `bool` and never allocates.
    IntCompare {
        /// The comparison.
        comparison: IntComparison,
        /// The value defined.
        result: Value,
        /// The left operand.
        left: Value,
        /// The right operand.
        right: Value,
    },
    /// `int.truth`: whether an `int` is true, which is whether it is not zero, as
    /// `int.__bool__` gives it.
    IntTruth {
        /// The `bool` defined.
        result: Value,
        /// The `int`.
        operand: Value,
    },
    /// `bool.not`: the other `bool`, as `not` gives it.
    BoolNot {
        /// The `bool` defined.
        result: Value,
        /// The `bool` turned.
        operand: Value,
    },
    /// `str.from_int`: the `str` of an `int`, in decimal, as `str()` writes it.
    StrFromInt {
        /// The value defined.
        result: Value,
        /// The `int`.
        value: Value,
    },
    /// `str.from_bool`: the `str` of a `bool`, `True` or `False`.
    StrFromBool {
        /// The value defined.
        result: Value,
        /// The `bool`.
        value: Value,
    },
    /// `call.runtime`: a call of a function of the runtime that cannot raise.
    CallRuntime {
        /// The function called.
        function: RuntimeFunction,
        /// Its arguments, borrowed for the call.
        arguments: Vec<Value>,
    },
    /// `retain`: a new reference to a value, which the frame then owns too.
    Retain {
        /// The value retained.
        value: Value,
    },
    /// `release`: the end of the frame's reference to a value it owns.
    Release {
        /// The value released.
        value: Value,
    },
    /// `global.load`: the value of a module variable the module has set, which the
    /// frame borrows.
    GlobalLoad {
        /// The value defined.
        result: Value,
        /// The global's name.
        global: String,
    },
    /// `global.store`: a value the frame owns moved into a module variable, whose old
    /// value, when it was set, is released.
    GlobalStore {
        /// The global's name.
        global: String,
        /// The value moved in.
        value: Value,
    },
    /// `global.clear`: the release of a module variable's value, when it is set, which
    /// leaves it unset, as CPython clears a module that finishes.
    GlobalClear {
        /// The global's name.
        global: String,
    },
}

/// An operation on two `int` values that cannot raise, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntBinaryOperation {
    /// `int.add`: the sum.
    Add,
    /// `int.sub`: the difference.
    Sub,
    /// `int.mul`: the product.
    Mul,
    /// `int.and`: the bitwise and.
    And,
    /// `int.or`: the bitwise or.
    Or,
    /// `int.xor`: the bitwise exclusive or.
    Xor,
    /// `int.min`: the smaller operand, the left when they are equal, as `min` gives it.
    Min,
    /// `int.max`: the larger operand, the left when they are equal, as `max` gives it.
    Max,
}

impl IntBinaryOperation {
    /// Returns the operation's name, such as `add`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Add => "add",
            Self::Sub => "sub",
            Self::Mul => "mul",
            Self::And => "and",
            Self::Or => "or",
            Self::Xor => "xor",
            Self::Min => "min",
            Self::Max => "max",
        }
    }
}

/// An operation on one `int` value that cannot raise, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntUnaryOperation {
    /// `int.neg`: the negation, `-x`.
    Neg,
    /// `int.invert`: the bitwise inversion, `~x`, which is `-x - 1`.
    Invert,
    /// `int.abs`: the absolute value, `abs(x)`.
    Abs,
}

impl IntUnaryOperation {
    /// Returns the operation's name, such as `neg`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Neg => "neg",
            Self::Invert => "invert",
            Self::Abs => "abs",
        }
    }
}

/// An operation on two `int` values that may raise, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntRaisingOperation {
    /// `int.lshift`: `left << right`, which raises `ValueError` for a negative count.
    Lshift,
    /// `int.rshift`: `left >> right`, which raises `ValueError` for a negative count.
    Rshift,
    /// `int.floordiv`: `left // right`, which raises `ZeroDivisionError` for a divisor of
    /// zero.
    Floordiv,
    /// `int.mod`: `left % right`, of the divisor's sign, which raises
    /// `ZeroDivisionError` for a divisor of zero.
    Mod,
}

impl IntRaisingOperation {
    /// Returns the operation's name, such as `lshift`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lshift => "lshift",
            Self::Rshift => "rshift",
            Self::Floordiv => "floordiv",
            Self::Mod => "mod",
        }
    }
}

/// A comparison of two `int` values, named as TyIR's text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntComparison {
    /// `int.eq`: `left == right`.
    Eq,
    /// `int.ne`: `left != right`.
    Ne,
    /// `int.lt`: `left < right`.
    Lt,
    /// `int.le`: `left <= right`.
    Le,
    /// `int.gt`: `left > right`.
    Gt,
    /// `int.ge`: `left >= right`.
    Ge,
}

impl IntComparison {
    /// Returns the comparison's name, such as `lt`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Lt => "lt",
            Self::Le => "le",
            Self::Gt => "gt",
            Self::Ge => "ge",
        }
    }
}

/// What ends a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminator {
    /// `return`: the end of the function, with its result, owned by the caller, or none
    /// for a function that returns `None`.
    Return(Option<Value>),
    /// `jump b(args)`: go to a block of the function.
    Jump(Successor),
    /// `branch v, b1(args), b2(args)`: go to `then` when the `Bool` `condition` is true,
    /// else to `otherwise`.
    Branch {
        /// The `Bool` that chooses the block.
        condition: Value,
        /// The block gone to when the condition is true.
        then: Successor,
        /// The block gone to when it is false.
        otherwise: Successor,
    },
    /// `call @f(args) line N, ok b1(args), error b2(args)`: a call of a function of the
    /// module, which may raise (ADR-0041), with its arguments, which the callee borrows.
    /// When it returns, `ok`'s block takes its result, which the caller owns, as its
    /// first parameter, unless the function returns `None`, then the successor's
    /// arguments; when it raises, `error`'s block runs, and the call's frame adds the
    /// source's line `line` to the traceback.
    Call {
        /// The function's name.
        function: String,
        /// The arguments, one for each parameter.
        arguments: Vec<Value>,
        /// The line of the source the call is written on, from 1.
        line: u32,
        /// The block gone to when the call returns.
        ok: Successor,
        /// The block gone to when it raises.
        error: Successor,
    },
    /// `int.OPERATION left, right line N, ok b1(args), error b2(args)`: an operation on
    /// two `int` values that may raise, such as `int.lshift`. When it gives a value,
    /// `ok`'s block takes it, a new reference the frame owns, as its first parameter, then
    /// the successor's arguments; when it raises, `error`'s block runs, and the frame
    /// adds the source's line `line` to the traceback.
    IntRaising {
        /// The operation.
        operation: IntRaisingOperation,
        /// The left operand.
        left: Value,
        /// The right operand.
        right: Value,
        /// The line of the source the operation is written on, from 1.
        line: u32,
        /// The block gone to with the result.
        ok: Successor,
        /// The block gone to when it raises.
        error: Successor,
    },
    /// `raise CLASS "message" line N, error b(args)`: a new exception of the built-in
    /// class named `class`, such as `ValueError`, with `message`, raised at the source's
    /// line `line`, which the frame adds to the traceback before it goes to `error`.
    Raise {
        /// The name of the exception's class.
        class: String,
        /// The exception's message, which may be empty.
        message: String,
        /// The line of the source the exception is raised at, from 1.
        line: u32,
        /// The block gone to with the exception raised.
        error: Successor,
    },
    /// `propagate`: the end of the function, which gives the exception being raised to
    /// its caller.
    Propagate,
}

/// A block a terminator goes to, with the arguments its parameters take, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Successor {
    pub(crate) block: BlockId,
    pub(crate) arguments: Vec<Value>,
}

impl Successor {
    /// Returns the successor `block`, whose parameters take `arguments`.
    #[must_use]
    pub const fn new(block: BlockId, arguments: Vec<Value>) -> Self {
        Self { block, arguments }
    }

    /// Returns the block gone to.
    #[must_use]
    pub const fn block(&self) -> BlockId {
        self.block
    }

    /// Returns the arguments of the block's parameters, in order.
    #[must_use]
    pub fn arguments(&self) -> &[Value] {
        &self.arguments
    }
}

/// A function of the runtime that generated code calls, by its C name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuntimeFunction {
    /// `typy_write_stdout`: writes a `str` to standard output's buffer.
    WriteStdout,
}

impl RuntimeFunction {
    /// Returns the function's C name, such as `typy_write_stdout`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::WriteStdout => "typy_write_stdout",
        }
    }

    /// Returns the types of the function's parameters.
    #[must_use]
    pub const fn parameters(self) -> &'static [Ty] {
        match self {
            Self::WriteStdout => &[Ty::Str],
        }
    }
}
