//! What a call of each built-in class lowers to, by the overload of its `__new__` the
//! call takes: `int` of an `int`, of a `str` in a base or of a `float`, `float` of an
//! `int`, a `float` or a `str`, and `bool` and `str` of a value of any class.

use typy_check::{Fill, MethodRef};
use typy_ir::{RaisingOperation, Ty};

use crate::builtins::{Call, texts};
use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

/// The lowering of a call of a built-in class, whose fills are those of the parameters
/// of its `__new__` after `cls`.
type Lowering = fn(&mut Lowerer<'_>, Call<'_>) -> Lowered;

/// Each overload of a built-in class's `__new__`, by the class and the overload's index,
/// with its lowering.
const CLASSES: [(&str, usize, Lowering); 9] = [
    ("int", 0, int),
    ("int", 1, int_of_text),
    ("int", 2, int_of_text),
    ("int", 3, int_of_float),
    ("float", 0, float_of_int),
    ("float", 1, float),
    ("float", 2, float_of_text),
    ("bool", 0, bool),
    ("str", 0, str),
];

/// Lowers a call of a built-in class through the overload `method` of its `__new__`.
pub(crate) fn construct(lowerer: &mut Lowerer<'_>, method: &MethodRef, call: Call<'_>) -> Lowered {
    let key = (lowerer.types.class(method.class).name(), method.overload);
    let &(.., lowering) = CLASSES
        .iter()
        .find(|&&(class, overload, _)| (class, overload) == key)
        .expect("the stubs declare only classes the lowering implements");
    lowering(lowerer, call)
}

/// Lowers `int()`, which is 0, and `int(x)` of an `int`, which is `x` itself, as
/// CPython gives an `int` back unchanged, or of a `bool`, the `int` 0 or 1.
fn int(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    match call.fills[0].indexes() {
        [_] => each_number(lowerer, call, RaisingOperation::IntFromFloat, &Ty::Int),
        _ => Lowered::borrowed(lowerer.builder.const_int(0_u64.into())),
    }
}

/// Lowers `int(text)` and `int(text, base)` of a `str` and an `int`: `str.to_int` of the
/// text and the base, 10 when none is given, as CPython reads a text alone, which may
/// raise; the two held until it gives its `int`, then released.
fn int_of_text(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    let held = lowerer.held.len();
    let text = lowerer.expr(&call.arguments[call.fills[0].indexes()[0]]);
    lowerer.hold(text);
    let base = match call.fills.get(1).map(Fill::indexes) {
        Some(&[index]) => lowerer.expr(&call.arguments[index]),
        _ => Lowered::borrowed(lowerer.builder.const_int(10_u64.into())),
    };
    lowerer.hold(base);
    let operands = vec![
        text.value.expect("a str has a value"),
        base.value.expect("an int has a value"),
    ];
    let result = lowerer.raising(RaisingOperation::StrToInt, operands, call.at);
    lowerer.let_go(held);
    text.release(&mut lowerer.builder);
    base.release(&mut lowerer.builder);
    result
}

/// Lowers `int(x)` of a `float`: `int.from_float`, its whole part, which raises
/// `OverflowError` for an infinity and `ValueError` for a NaN.
fn int_of_float(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    each_number(lowerer, call, RaisingOperation::IntFromFloat, &Ty::Int)
}

/// Lowers `float(x)` of an `int`: `float.from_int`, the nearest `float`, which raises
/// `OverflowError` past the largest double, the `int` held until it gives its `float`.
fn float_of_int(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    each_number(lowerer, call, RaisingOperation::FloatFromInt, &Ty::Float)
}

/// Lowers `float()`, which is 0.0, and `float(x)` of a `float`, which is `x` itself, as
/// CPython gives a `float` back unchanged.
fn float(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    match call.fills[0].indexes() {
        [_] => each_number(lowerer, call, RaisingOperation::FloatFromInt, &Ty::Float),
        _ => Lowered::borrowed(lowerer.builder.const_float(0.0)),
    }
}

/// Returns `operation` of the one argument of `call`, a number or a union of numbers, of
/// each member that is not of the type `kept` once a `bool` is the `int` 0 or 1, which
/// is itself: so `float(x)` of a `float` place that holds an `int` converts it, `int(x)`
/// gives an `int` back, and `int(True)` is 1. The argument is held until the operation gives its result, then released.
fn each_number(
    lowerer: &mut Lowerer<'_>,
    call: Call<'_>,
    operation: RaisingOperation,
    kept: &Ty,
) -> Lowered {
    let held = lowerer.held.len();
    let argument = lowerer.expr(&call.arguments[call.fills[0].indexes()[0]]);
    lowerer.hold(argument);
    let result = lowerer.each_member(&[argument], &mut |lowerer, members| {
        // A `bool` is the `int` 0 or 1, so `int(True)` is 1 and `float(True)` 1.0.
        let member = lowerer.as_int(members[0]);
        let value = member.value.expect("a number has a value");
        if lowerer.builder.ty(value) == kept {
            return member;
        }
        lowerer.raising(operation, vec![value], call.at)
    });
    lowerer.let_go(held);
    // A result that is the argument itself keeps the reference the frame owns.
    if result.value == argument.value {
        return argument;
    }
    argument.release(&mut lowerer.builder);
    result
}

/// Lowers `float(text)` of a `str`: `str.to_float`, which raises `ValueError` for a text
/// CPython does not read as a `float`, the text held until it gives its `float`.
fn float_of_text(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    converted(
        lowerer,
        call,
        RaisingOperation::StrToFloat,
        "a str has a value",
    )
}

/// Returns `operation` of the one argument of `call`, which may raise, so the argument
/// is held until the operation gives its result, then released.
fn converted(
    lowerer: &mut Lowerer<'_>,
    call: Call<'_>,
    operation: RaisingOperation,
    valued: &str,
) -> Lowered {
    let held = lowerer.held.len();
    let argument = lowerer.expr(&call.arguments[call.fills[0].indexes()[0]]);
    lowerer.hold(argument);
    let result = lowerer.raising(operation, vec![argument.value.expect(valued)], call.at);
    lowerer.let_go(held);
    argument.release(&mut lowerer.builder);
    result
}

/// Lowers `bool()`, which is `False`, and `bool(x)`, the truth of `x`, which the checker
/// gives the call as its argument.
fn bool(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    match call.fills[0].indexes() {
        [index] => lowerer.expr(&call.arguments[*index]),
        _ => Lowered::borrowed(lowerer.builder.const_bool(false)),
    }
}

/// Lowers `str()`, which is the empty `str`, and `str(x)`, the `str` of `x` as `print`
/// writes it, which for a `str` is `x` itself.
fn str(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    match call.fills[0].indexes() {
        [index] => texts::of(lowerer, &call.arguments[*index], call.at, texts::text),
        _ => Lowered::borrowed(lowerer.builder.const_str("")),
    }
}
