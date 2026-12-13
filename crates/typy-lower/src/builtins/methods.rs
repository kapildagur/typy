//! What each built-in method lowers to: an operation of TyIR on its receiver and its
//! argument, or on its receiver alone, and `**` with a literal exponent as
//! multiplications.

use typy_check::{Constant, Expr, ExprKind, MethodRef};
use typy_ir::{
    Comparison, FloatBinaryOperation, FloatUnaryOperation, FunctionBuilder, IntBinaryOperation,
    IntUnaryOperation, RaisingOperation, Value,
};
use typy_types::{TypeId, TypeTable};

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

/// Each built-in method on two `float` values whose result is a `float`, by its class,
/// its name and whether it is reached reflected, with the operation it lowers to, which
/// takes the operands as they are written: `1 - 1.5` reaches `float.__rsub__`
/// reflected, and is `float.sub` of 1 and 1.5.
const FLOAT_ARITHMETIC: [(&str, &str, bool, FloatBinaryOperation); 6] = [
    ("float", "__add__", false, FloatBinaryOperation::Add),
    ("float", "__sub__", false, FloatBinaryOperation::Sub),
    ("float", "__mul__", false, FloatBinaryOperation::Mul),
    ("float", "__radd__", true, FloatBinaryOperation::Add),
    ("float", "__rsub__", true, FloatBinaryOperation::Sub),
    ("float", "__rmul__", true, FloatBinaryOperation::Mul),
];

/// Each built-in comparison of a `float` with a `float` or an `int`, by its class, its
/// name and whether it is reached reflected, with the comparison of the `float`, its
/// receiver, to the other it lowers to: `1 < 1.5` reaches `float.__gt__` reflected.
const FLOAT_COMPARISONS: [(&str, &str, bool, Comparison); 12] = [
    ("float", "__eq__", false, Comparison::Eq),
    ("float", "__ne__", false, Comparison::Ne),
    ("float", "__lt__", false, Comparison::Lt),
    ("float", "__le__", false, Comparison::Le),
    ("float", "__gt__", false, Comparison::Gt),
    ("float", "__ge__", false, Comparison::Ge),
    ("float", "__eq__", true, Comparison::Eq),
    ("float", "__ne__", true, Comparison::Ne),
    ("float", "__lt__", true, Comparison::Lt),
    ("float", "__le__", true, Comparison::Le),
    ("float", "__gt__", true, Comparison::Gt),
    ("float", "__ge__", true, Comparison::Ge),
];

/// Each built-in method that may raise, by its class, its name and whether it is reached
/// reflected, with the operation it lowers to and the order it takes the operands in:
/// `3 * 'ab'` reaches `str.__rmul__` reflected and repeats `'ab'`, its receiver first,
/// and `1 / 1.5` reaches `float.__rtruediv__` reflected and divides 1 by 1.5, as written.
#[rustfmt::skip]
const RAISING: [(&str, &str, bool, (RaisingOperation, Order)); 16] = [
    ("int", "__lshift__", false, (RaisingOperation::IntLshift, Order::Written)),
    ("int", "__rshift__", false, (RaisingOperation::IntRshift, Order::Written)),
    ("int", "__floordiv__", false, (RaisingOperation::IntFloordiv, Order::Written)),
    ("int", "__mod__", false, (RaisingOperation::IntMod, Order::Written)),
    ("int", "__truediv__", false, (RaisingOperation::IntTruediv, Order::Written)),
    ("str", "__mul__", false, (RaisingOperation::StrRepeat, Order::Written)),
    ("str", "__rmul__", true, (RaisingOperation::StrRepeat, Order::Receiver)),
    ("str", "__getitem__", false, (RaisingOperation::StrGetitem, Order::Written)),
    ("float", "__truediv__", false, (RaisingOperation::FloatTruediv, Order::Written)),
    ("float", "__rtruediv__", true, (RaisingOperation::FloatTruediv, Order::Written)),
    ("float", "__floordiv__", false, (RaisingOperation::FloatFloordiv, Order::Written)),
    ("float", "__rfloordiv__", true, (RaisingOperation::FloatFloordiv, Order::Written)),
    ("float", "__mod__", false, (RaisingOperation::FloatMod, Order::Written)),
    ("float", "__rmod__", true, (RaisingOperation::FloatMod, Order::Written)),
    ("float", "__pow__", false, (RaisingOperation::FloatPow, Order::Written)),
    ("float", "__rpow__", true, (RaisingOperation::FloatPow, Order::Written)),
];

/// The order an operation that may raise takes its two operands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Order {
    /// As they are written, left then right.
    Written,
    /// The method's receiver first, which the rows of methods reached reflected take:
    /// the right operand, then the left.
    Receiver,
}

/// Each built-in comparison of two `int` values, by its class, its name and whether it
/// is reached reflected, with the comparison it lowers to.
const COMPARISONS: [(&str, &str, bool, Comparison); 6] = [
    ("int", "__eq__", false, Comparison::Eq),
    ("int", "__ne__", false, Comparison::Ne),
    ("int", "__lt__", false, Comparison::Lt),
    ("int", "__le__", false, Comparison::Le),
    ("int", "__gt__", false, Comparison::Gt),
    ("int", "__ge__", false, Comparison::Ge),
];

/// The built-in method that joins two `str` values, by its class, its name and whether
/// it is reached reflected: `str.__add__`.
const CONCAT: (&str, &str, bool) = ("str", "__add__", false);

/// Each built-in comparison of a `str`, by its class, its name and whether it is reached
/// reflected, with the comparison it lowers to: `==` and `!=` with a value of any class,
/// which `1 == 'a'` reaches reflected, and the order of two `str` values.
const TEXT_COMPARISONS: [(&str, &str, bool, Comparison); 8] = [
    ("str", "__eq__", false, Comparison::Eq),
    ("str", "__eq__", true, Comparison::Eq),
    ("str", "__ne__", false, Comparison::Ne),
    ("str", "__ne__", true, Comparison::Ne),
    ("str", "__lt__", false, Comparison::Lt),
    ("str", "__le__", false, Comparison::Le),
    ("str", "__gt__", false, Comparison::Gt),
    ("str", "__ge__", false, Comparison::Ge),
];

/// Each built-in method that takes its receiver alone, by its class and its name, with
/// the `int` operation it lowers to, or none for one that returns its receiver, as
/// `int.__pos__` does.
const UNARY: [(&str, &str, Unary); 5] = [
    ("int", "__neg__", Unary::Int(IntUnaryOperation::Neg)),
    ("int", "__pos__", Unary::Itself),
    ("int", "__invert__", Unary::Int(IntUnaryOperation::Invert)),
    ("float", "__neg__", Unary::Float(FloatUnaryOperation::Neg)),
    ("float", "__pos__", Unary::Itself),
];

/// What a method of a built-in class on one value lowers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unary {
    /// An operation on an `int`, whose result the frame owns.
    Int(IntUnaryOperation),
    /// An operation on a `float`, which holds no reference.
    Float(FloatUnaryOperation),
    /// The operand itself, as `+x` gives it.
    Itself,
}

/// How each built-in class's `__bool__` gives a value's truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Truth {
    /// `int.truth`: whether the `int` is not zero.
    Int,
    /// Always false, as for `None`.
    False,
    /// Whether the `str` is not empty, by `str.__len__`.
    Length,
    /// Whether the `float` is not zero, `float.ne` of it and `0.0`, which holds of a NaN.
    Float,
}

/// Each built-in class that defines `__bool__`, or `__len__` without it, with how it
/// gives a value's truth.
const TRUTHS: [(&str, Truth); 4] = [
    ("int", Truth::Int),
    ("float", Truth::Float),
    ("NoneType", Truth::False),
    ("str", Truth::Length),
];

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
        Truth::Length => {
            let length = builder.str_len(value.expect("a str has a value"));
            builder.int_truth(length)
        }
        Truth::Float => {
            let zero = builder.const_float(0.0);
            builder.float_compare(Comparison::Ne, value.expect("a float has a value"), zero)
        }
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
    let value = operand.value.expect("an operand has a value");
    match operation {
        Unary::Itself => operand,
        Unary::Float(operation) => Lowered::borrowed(builder.float_unary(operation, value)),
        Unary::Int(operation) => {
            let result = builder.int_unary(operation, value);
            operand.release(builder);
            Lowered::owned(result)
        }
    }
}

/// Returns the operation that may raise the method `method`, reached reflected when
/// `reflected`, lowers to, or `None` for a method that cannot raise.
pub(crate) fn raising(
    types: &TypeTable,
    method: &MethodRef,
    reflected: bool,
) -> Option<(RaisingOperation, Order)> {
    let key = (
        types.class(method.class).name(),
        method.name.as_str(),
        reflected,
    );
    row(&RAISING, key)
}

/// Returns the value of the method `method`, reached reflected when `reflected`, applied
/// to its receiver and its argument, the two `operands` with their types in the order
/// they are written: an `int` or a `str` the frame owns, or a `bool` or a `float`, which
/// holds no reference, so the frame has nothing to release. `==` and `!=` of a `str` and a value
/// of another class give `False` and `True`, as `str.__eq__` gives no other answer.
pub(crate) fn method(
    types: &TypeTable,
    builder: &mut FunctionBuilder,
    (method, reflected): (&MethodRef, bool),
    operands: [(Lowered, TypeId); 2],
) -> Lowered {
    let key = (
        types.class(method.class).name(),
        method.name.as_str(),
        reflected,
    );
    let [(left, left_type), (right, right_type)] = operands;
    let both_str = [left_type, right_type].iter().all(|&ty| {
        types
            .class_of(ty)
            .is_some_and(|class| types.class(class).name() == "str")
    });
    if let Some(comparison) = row(&TEXT_COMPARISONS, key) {
        if !both_str {
            return Lowered::borrowed(builder.const_bool(comparison == Comparison::Ne));
        }
        let pair = (value(left), value(right));
        return Lowered::borrowed(builder.str_compare(comparison, pair.0, pair.1));
    }
    let (left, right) = (value(left), value(right));
    if key == CONCAT {
        return Lowered::owned(builder.str_concat(left, right));
    }
    if let Some(operation) = row(&ARITHMETIC, key) {
        return Lowered::owned(builder.int_binary(operation, left, right));
    }
    if let Some(operation) = row(&FLOAT_ARITHMETIC, key) {
        return Lowered::borrowed(builder.float_binary(operation, left, right));
    }
    if let Some(comparison) = row(&FLOAT_COMPARISONS, key) {
        let (receiver, other, other_type) = if reflected {
            (right, left, left_type)
        } else {
            (left, right, right_type)
        };
        let compared = if is_int(types, other_type) {
            builder.float_int_compare(comparison, receiver, other)
        } else {
            builder.float_compare(comparison, receiver, other)
        };
        return Lowered::borrowed(compared);
    }
    let comparison =
        row(&COMPARISONS, key).expect("the stubs declare only methods the lowering implements");
    Lowered::borrowed(builder.int_compare(comparison, left, right))
}

/// Returns whether the method `method` takes an `int` operand as the `float` nearest it,
/// as each method of `float` does but its comparisons, which compare an `int` exactly.
pub(crate) fn converts_int(types: &TypeTable, method: &MethodRef) -> bool {
    types.class(method.class).name() == "float"
        && !FLOAT_COMPARISONS
            .iter()
            .any(|&(_, name, ..)| name == method.name)
}

/// Returns whether `ty` is the type of an `int`.
fn is_int(types: &TypeTable, ty: TypeId) -> bool {
    types
        .class_of(ty)
        .is_some_and(|class| types.class(class).name() == "int")
}

/// Returns the value an operand of a method other than `==` and `!=` of a `str` holds.
fn value(operand: Lowered) -> Value {
    operand
        .value
        .expect("an operand of a method of a number or of a str has a value")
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
