//! What each built-in method lowers to: an operation of TyIR on its receiver and its
//! argument, or on its receiver alone, and `**` with a literal exponent as
//! multiplications.

use typy_check::{Constant, Expr, ExprKind, MethodRef};
use typy_ir::{
    FunctionBuilder, IntBinaryOperation, IntComparison, IntRaisingOperation, IntUnaryOperation,
    Value,
};
use typy_types::TypeTable;

use crate::ownership::Lowered;

/// Each built-in method on two `int` values whose result is an `int`, by its class, its
/// name and whether it is reached reflected, with the operation it lowers to.
const ARITHMETIC: [(&str, &str, bool, IntBinaryOperation); 6] = [
    ("int", "__add__", false, IntBinaryOperation::Add),
    ("int", "__sub__", false, IntBinaryOperation::Sub),
    ("int", "__mul__", false, IntBinaryOperation::Mul),
    ("int", "__and__", false, IntBinaryOperation::And),
    ("int", "__or__", false, IntBinaryOperation::Or),
    ("int", "__xor__", false, IntBinaryOperation::Xor),
];

/// Each built-in method on two `int` values that may raise, by its class, its name and
/// whether it is reached reflected, with the operation it lowers to.
const RAISING: [(&str, &str, bool, IntRaisingOperation); 4] = [
    ("int", "__lshift__", false, IntRaisingOperation::Lshift),
    ("int", "__rshift__", false, IntRaisingOperation::Rshift),
    ("int", "__floordiv__", false, IntRaisingOperation::Floordiv),
    ("int", "__mod__", false, IntRaisingOperation::Mod),
];

/// Each built-in comparison of two `int` values, by its class, its name and whether it
/// is reached reflected, with the comparison it lowers to.
const COMPARISONS: [(&str, &str, bool, IntComparison); 6] = [
    ("int", "__eq__", false, IntComparison::Eq),
    ("int", "__ne__", false, IntComparison::Ne),
    ("int", "__lt__", false, IntComparison::Lt),
    ("int", "__le__", false, IntComparison::Le),
    ("int", "__gt__", false, IntComparison::Gt),
    ("int", "__ge__", false, IntComparison::Ge),
];

/// Each built-in method that takes its receiver alone, by its class and its name, with
/// the `int` operation it lowers to, or none for one that returns its receiver, as
/// `int.__pos__` does.
const UNARY: [(&str, &str, Option<IntUnaryOperation>); 3] = [
    ("int", "__neg__", Some(IntUnaryOperation::Neg)),
    ("int", "__pos__", None),
    ("int", "__invert__", Some(IntUnaryOperation::Invert)),
];

/// How each built-in class's `__bool__` gives a value's truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Truth {
    /// `int.truth`: whether the `int` is not zero.
    Int,
    /// Always false, as for `None`.
    False,
}

/// Each built-in class that defines `__bool__`, with how it gives a value's truth.
const TRUTHS: [(&str, Truth); 2] = [("int", Truth::Int), ("NoneType", Truth::False)];

/// Returns the truth of `operand` that its class's `__bool__`, `method`, gives, a
/// `bool`, which holds no reference, once `operand` is released.
pub(crate) fn truth(
    types: &TypeTable,
    builder: &mut FunctionBuilder,
    method: &MethodRef,
    operand: Lowered,
) -> Lowered {
    let result = test(types, builder, method, operand.value);
    operand.release(builder);
    Lowered::borrowed(result)
}

/// Returns the truth that the `__bool__` of its class, `method`, gives the value `value`,
/// none for `None`, leaving the value as it is.
pub(crate) fn test(
    types: &TypeTable,
    builder: &mut FunctionBuilder,
    method: &MethodRef,
    value: Option<Value>,
) -> Value {
    let class = types.class(method.class).name();
    let &(_, truth) = TRUTHS
        .iter()
        .find(|&&(owner, _)| owner == class)
        .expect("the stubs declare only methods the lowering implements");
    match truth {
        Truth::Int => builder.int_truth(value.expect("an int has a value")),
        Truth::False => builder.const_bool(false),
    }
}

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

/// Returns the operation that may raise the method `method`, reached reflected when
/// `reflected`, lowers to, or `None` for a method that cannot raise.
pub(crate) fn raising(
    types: &TypeTable,
    method: &MethodRef,
    reflected: bool,
) -> Option<IntRaisingOperation> {
    let key = (
        types.class(method.class).name(),
        method.name.as_str(),
        reflected,
    );
    row(&RAISING, key)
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
    let key = (
        types.class(method.class).name(),
        method.name.as_str(),
        reflected,
    );
    if let Some(operation) = row(&ARITHMETIC, key) {
        return Lowered::owned(builder.int_binary(operation, left, right));
    }
    let comparison =
        row(&COMPARISONS, key).expect("the stubs declare only methods the lowering implements");
    Lowered::borrowed(builder.int_compare(comparison, left, right))
}

/// Returns what the row of `table` for the method `key`, its class, its name and whether
/// it is reached reflected, lowers to.
fn row<T: Copy>(table: &[(&str, &str, bool, T)], key: (&str, &str, bool)) -> Option<T> {
    table
        .iter()
        .find(|&&(owner, name, way, _)| (owner, name, way) == key)
        .map(|&(.., lowered)| lowered)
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
