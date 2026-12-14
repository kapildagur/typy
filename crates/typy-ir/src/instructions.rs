//! The instructions of TyIR, each of which defines at most one value, and the
//! terminators that end a block.

// The enums of TyIR are exhaustive, so an instruction a release adds fails to compile
// wherever the code generator does not handle it yet.

use typy_lexer::{Integer, Text};

use crate::operations::{
    Comparison, FloatBinaryOperation, FloatUnaryOperation, IntBinaryOperation, IntUnaryOperation,
    RaisingOperation, RuntimeFunction,
};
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
    /// `const.float`: a `float` constant.
    ConstFloat {
        /// The value defined.
        result: Value,
        /// The bits of the double, as `f64::to_bits` gives them, so a NaN keeps its own.
        bits: u64,
    },
    /// `float.OPERATION`: an operation on two `float` values that cannot raise, such as
    /// `float.add`.
    FloatBinary {
        /// The operation.
        operation: FloatBinaryOperation,
        /// The value defined.
        result: Value,
        /// The left operand.
        left: Value,
        /// The right operand.
        right: Value,
    },
    /// `float.COMPARISON`: a comparison of two `float` values, such as `float.lt`, which
    /// gives a `bool`; only `float.ne` holds of a NaN, as in Python.
    FloatCompare {
        /// The comparison.
        comparison: Comparison,
        /// The value defined.
        result: Value,
        /// The left operand.
        left: Value,
        /// The right operand.
        right: Value,
    },
    /// `float.COMPARISON_int`: a comparison of a `float` with an `int`, such as
    /// `float.lt_int`, exact, as Python compares them, with no conversion of the `int`;
    /// only `float.ne_int` holds of a NaN.
    FloatIntCompare {
        /// The comparison, of the `float` to the `int`.
        comparison: Comparison,
        /// The value defined.
        result: Value,
        /// The `float`.
        left: Value,
        /// The `int`.
        right: Value,
    },
    /// `float.OPERATION`: an operation on one `float` value, such as `float.neg`.
    FloatUnary {
        /// The operation.
        operation: FloatUnaryOperation,
        /// The value defined.
        result: Value,
        /// The operand.
        operand: Value,
    },
    /// `str.from_float`: the `str` of a `float`, as `repr()` writes it, a new reference
    /// the frame owns.
    StrFromFloat {
        /// The value defined.
        result: Value,
        /// The `float`.
        value: Value,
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
        comparison: Comparison,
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
    /// `identical`: whether two values of one type are one object, a `bool`: the same
    /// bits, as a value held without the heap is one object when its class and its bits
    /// are the same, and a reference is when it refers to the same object (EXP-30,
    /// ADR-0036).
    Identical {
        /// The `bool` defined.
        result: Value,
        /// The left operand.
        left: Value,
        /// The right operand, of the left one's type.
        right: Value,
    },
    /// `int.from_bool`: the `int` 0 or 1 of a `bool`, as `int` takes a `bool`, its
    /// subclass, in arithmetic, comparisons and indexes; inline, so it holds no
    /// reference.
    IntFromBool {
        /// The `int` defined.
        result: Value,
        /// The `bool`.
        operand: Value,
    },
    /// `bool.not`: the other `bool`, as `not` gives it.
    BoolNot {
        /// The `bool` defined.
        result: Value,
        /// The `bool` turned.
        operand: Value,
    },
    /// `str.from_int`: the `str` of an `int`, every digit of it in decimal.
    #[deprecated(
        since = "0.5.0",
        note = "use `RaisingOperation::StrFromInt`, which raises `ValueError` past 4,300 \
                digits as `str()` does"
    )]
    StrFromInt {
        /// The value defined.
        result: Value,
        /// The `int`.
        value: Value,
    },
    /// `str.len`: the number of code points of a `str`, an `int`, as `len()` counts them.
    StrLen {
        /// The `int` defined.
        result: Value,
        /// The `str`.
        operand: Value,
    },
    /// `str.repr`: the `str` `repr()` writes for a `str`, between quotes with its escapes,
    /// a new reference the frame owns.
    StrRepr {
        /// The value defined.
        result: Value,
        /// The `str`.
        operand: Value,
    },
    /// `str.concat`: the `str` of two `str` values joined, a new reference the frame
    /// owns.
    StrConcat {
        /// The value defined.
        result: Value,
        /// The left operand.
        left: Value,
        /// The right operand.
        right: Value,
    },
    /// `str.COMPARISON`: a comparison of two `str` values by their code points, such as
    /// `str.lt`, which gives a `bool`.
    StrCompare {
        /// The comparison.
        comparison: Comparison,
        /// The value defined.
        result: Value,
        /// The left operand.
        left: Value,
        /// The right operand.
        right: Value,
    },
    /// `str.from_bool`: the `str` of a `bool`, `True` or `False`.
    StrFromBool {
        /// The value defined.
        result: Value,
        /// The `bool`.
        value: Value,
    },
    /// `union.wrap`: a value made a member of the union `ty`, the type of `result`, its
    /// tag that of the member of the value's type. The union holds the value's reference,
    /// if any, so a frame that owns the value owns the union instead.
    UnionWrap {
        /// The union defined.
        result: Value,
        /// The member's value.
        value: Value,
        /// The union's type.
        ty: Ty,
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
    /// `FAMILY.OPERATION operands line N, ok b1(args), error b2(args)`: an operation that
    /// may raise, such as `int.lshift`, on the operands its kind takes. When it gives a
    /// value, `ok`'s block takes it, a new reference the frame owns, as its first
    /// parameter, then the successor's arguments; when it raises, `error`'s block runs,
    /// and the frame adds the source's line `line` to the traceback.
    Raising {
        /// The operation.
        operation: RaisingOperation,
        /// The operands, in the order the operation takes them.
        operands: Vec<Value>,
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
    /// `match v, b1(args), b2(args), ...`: go to the arm of the member of the union `v`
    /// its tag names, one arm for each member in order, whose block takes the member's
    /// value as its first parameter, but for `None`, then the arm's arguments. The value
    /// borrows the union's reference.
    Match {
        /// The union.
        value: Value,
        /// The arm of each member, in the order of the members.
        arms: Vec<Successor>,
    },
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
