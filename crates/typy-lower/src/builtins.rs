//! What each built-in method and function lowers to: an operation of TyIR, or, for
//! `print`, the `str` of each value written with the separator and the end.

use typy_check::{Constant, Expr, ExprKind, Fill, MethodRef};
use typy_ir::{
    FunctionBuilder, IntBinaryOperation, IntComparison, IntUnaryOperation, RuntimeFunction, Value,
};
use typy_types::TypeTable;

use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

/// How `str()` of a value of a class is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Text {
    /// An `int` in decimal.
    Int,
    /// `True` or `False`.
    Bool,
    /// The text `None`.
    None,
}

/// Each built-in class whose values `print` writes, with how it writes them.
const TEXTS: [(&str, Text); 3] = [
    ("int", Text::Int),
    ("bool", Text::Bool),
    ("NoneType", Text::None),
];

/// What a built-in method of a receiver and one argument lowers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Binary {
    /// An operation on two `int` values, whose result the frame owns.
    Int(IntBinaryOperation),
    /// A comparison of two `int` values, whose result is a `bool`.
    Compare(IntComparison),
}

/// Each built-in method, by its class, its name and whether it is reached reflected,
/// with the operation it lowers to.
const METHODS: [(&str, &str, bool, Binary); 12] = [
    (
        "int",
        "__add__",
        false,
        Binary::Int(IntBinaryOperation::Add),
    ),
    (
        "int",
        "__sub__",
        false,
        Binary::Int(IntBinaryOperation::Sub),
    ),
    (
        "int",
        "__mul__",
        false,
        Binary::Int(IntBinaryOperation::Mul),
    ),
    (
        "int",
        "__and__",
        false,
        Binary::Int(IntBinaryOperation::And),
    ),
    ("int", "__or__", false, Binary::Int(IntBinaryOperation::Or)),
    (
        "int",
        "__xor__",
        false,
        Binary::Int(IntBinaryOperation::Xor),
    ),
    ("int", "__eq__", false, Binary::Compare(IntComparison::Eq)),
    ("int", "__ne__", false, Binary::Compare(IntComparison::Ne)),
    ("int", "__lt__", false, Binary::Compare(IntComparison::Lt)),
    ("int", "__le__", false, Binary::Compare(IntComparison::Le)),
    ("int", "__gt__", false, Binary::Compare(IntComparison::Gt)),
    ("int", "__ge__", false, Binary::Compare(IntComparison::Ge)),
];

/// Each built-in method that takes its receiver alone, by its class and its name, with
/// the `int` operation it lowers to, or none for one that returns its receiver, as
/// `int.__pos__` does.
const UNARY: [(&str, &str, Option<IntUnaryOperation>); 3] = [
    ("int", "__neg__", Some(IntUnaryOperation::Neg)),
    ("int", "__pos__", None),
    ("int", "__invert__", Some(IntUnaryOperation::Invert)),
];

/// Returns the value of the method `method` applied to `operand` alone: a new value the
/// frame owns, once `operand` is released, or `operand` itself.
pub(crate) fn unary(
    types: &TypeTable,
    builder: &mut FunctionBuilder,
    method: &MethodRef,
    operand: Lowered,
) -> Lowered {
    let key = (types.class(method.class).name(), method.name.as_str());
    let &(.., operation) = UNARY
        .iter()
        .find(|&&(owner, name, _)| (owner, name) == key)
        .expect("the stubs declare only methods the lowering implements");
    let Some(operation) = operation else {
        return operand;
    };
    let value = operand.value.expect("an operand has a value");
    let result = builder.int_unary(operation, value);
    operand.release(builder);
    Lowered::owned(result)
}

/// Returns the value of the method `method` applied to the receiver `left` and the
/// argument `right`: an `int` the frame owns, or a `bool`, which holds no reference, so
/// the frame has nothing to release.
pub(crate) fn method(
    types: &TypeTable,
    builder: &mut FunctionBuilder,
    method: &MethodRef,
    reflected: bool,
    (left, right): (Value, Value),
) -> Lowered {
    let class = types.class(method.class).name();
    let key = (class, method.name.as_str(), reflected);
    let &(.., operation) = METHODS
        .iter()
        .find(|&&(owner, name, way, _)| (owner, name, way) == key)
        .expect("the stubs declare only methods the lowering implements");
    match operation {
        Binary::Int(operation) => Lowered::owned(builder.int_binary(operation, left, right)),
        Binary::Compare(comparison) => {
            Lowered::borrowed(builder.int_compare(comparison, left, right))
        }
    }
}

/// Returns the limbs of the exponent `right`, least significant first, when `method` is
/// `int.__pow__`, which the checker takes only with a non-negative integer literal, or
/// `None` for any other method.
pub(crate) fn exponent<'tree>(
    types: &TypeTable,
    method: &MethodRef,
    right: &'tree Expr,
) -> Option<&'tree [u64]> {
    let power = (types.class(method.class).name(), method.name.as_str()) == ("int", "__pow__");
    match right.kind() {
        ExprKind::Constant(Constant::Int(value)) if power => Some(value.limbs()),
        _ => None,
    }
}

/// Returns `base ** exponent`, for the limbs of a literal exponent, least significant
/// first, as multiplications, as CPython's binary exponentiation goes: from the
/// exponent's highest bit down, the result is squared at each further bit and then
/// multiplied by `base` where the bit is set, so `x ** 5` is `(x * x) * (x * x) * x`.
/// Each partial result is released once used. `x ** 0` is 1, and `x ** 1` is `base`
/// itself.
pub(crate) fn power(builder: &mut FunctionBuilder, base: Lowered, exponent: &[u64]) -> Lowered {
    let mut bits = exponent
        .iter()
        .rev()
        .flat_map(|&limb| (0..64).rev().map(move |place| (limb >> place) & 1 == 1))
        .skip_while(|&bit| !bit);
    if bits.next().is_none() {
        base.release(builder);
        return Lowered::borrowed(builder.const_int(1_u64.into()));
    }
    let value = base.value.expect("an operand has a value");
    let mut result = Lowered::borrowed(value);
    for bit in bits {
        let partial = result.value.expect("a partial result has a value");
        result = times(builder, result, partial);
        if bit {
            result = times(builder, result, value);
        }
    }
    if result.value == base.value {
        return base;
    }
    base.release(builder);
    result
}

/// Returns `partial * factor`, owned by the frame, with `partial` released.
fn times(builder: &mut FunctionBuilder, partial: Lowered, factor: Value) -> Lowered {
    let value = partial.value.expect("a partial result has a value");
    let product = builder.int_binary(IntBinaryOperation::Mul, value, factor);
    partial.release(builder);
    Lowered::owned(product)
}

/// The lowering of a call of a built-in function, with its arguments and what fills
/// each parameter.
type Lowering = fn(&mut Lowerer<'_>, &[Expr], &[Fill]) -> Lowered;

/// Each built-in function with its lowering.
const FUNCTIONS: [(&str, Lowering); 2] = [("print", print), ("abs", abs)];

/// Lowers a call of the built-in function `name`.
pub(crate) fn call(
    lowerer: &mut Lowerer<'_>,
    name: &str,
    arguments: &[Expr],
    fills: &[Fill],
) -> Lowered {
    let &(_, lowering) = FUNCTIONS
        .iter()
        .find(|(function, _)| *function == name)
        .expect("the stubs declare only functions the lowering implements");
    lowering(lowerer, arguments, fills)
}

/// Lowers a call of `abs` with its argument, which fills its one parameter, an `int`:
/// `int.abs` of it, owned by the frame, with the argument released.
fn abs(lowerer: &mut Lowerer<'_>, arguments: &[Expr], fills: &[Fill]) -> Lowered {
    let operand = lowerer.expr(&arguments[fills[0].indexes()[0]]);
    let value = operand.value.expect("an int has a value");
    let result = lowerer.builder.int_unary(IntUnaryOperation::Abs, value);
    operand.release(&mut lowerer.builder);
    Lowered::owned(result)
}

/// Lowers a call of `print` with `arguments` and what fills its parameters `values`,
/// `sep` and `end`: each argument evaluated in order, then the `str` of each value
/// written, the separator between two, and the end. A separator or an end of `None` is
/// the default, `" "` or `"\n"`, as in CPython.
fn print(lowerer: &mut Lowerer<'_>, arguments: &[Expr], fills: &[Fill]) -> Lowered {
    let values: Vec<Lowered> = arguments
        .iter()
        .map(|argument| lowerer.expr(argument))
        .collect();
    for (position, &index) in fills[0].indexes().iter().enumerate() {
        if position > 0 {
            lowerer.write(" ");
        }
        let argument = values[index];
        let types = lowerer.types;
        let class = types
            .class_of(arguments[index].ty())
            .expect("the checker gives each expression of 0.5 one class");
        let &(_, how) = TEXTS
            .iter()
            .find(|(name, _)| *name == types.class(class).name())
            .expect("print writes each class the stubs declare");
        let text = match how {
            Text::Int => {
                let value = argument.value.expect("an int has a value");
                Lowered::owned(lowerer.builder.str_from_int(value))
            }
            Text::Bool => {
                let value = argument.value.expect("a bool has a value");
                Lowered::borrowed(lowerer.builder.str_from_bool(value))
            }
            Text::None => Lowered::borrowed(lowerer.builder.const_str("None")),
        };
        argument.release(&mut lowerer.builder);
        let text_value = text.value.expect("a str has a value");
        lowerer
            .builder
            .call_runtime(RuntimeFunction::WriteStdout, vec![text_value]);
        text.release(&mut lowerer.builder);
    }
    lowerer.write("\n");
    Lowered::NOTHING
}
