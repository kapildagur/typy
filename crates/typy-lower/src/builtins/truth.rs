//! The truth of a value of each built-in class, as its `__bool__` gives it, or its
//! `__len__` without one: `if`, `while`, `not`, `and`, `or` and `bool()` test it.

use typy_check::MethodRef;
use typy_ir::{Comparison, FunctionBuilder, Ty, Value};
use typy_types::TypeTable;

use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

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

/// Returns the truth of `operand`, a `bool` that holds no reference, as the `__bool__` of
/// its class, `method`, gives it, of each member of a union of an `int` and a `float`
/// (ADR-0015); the operand stays as it is.
pub(crate) fn truth_value(
    lowerer: &mut Lowerer<'_>,
    method: &MethodRef,
    operand: Lowered,
) -> Lowered {
    lowerer.each_member(&[operand], &mut |lowerer, members| {
        let boolean = members[0]
            .value
            .is_some_and(|held| *lowerer.builder.ty(held) == Ty::Bool);
        if boolean {
            return members[0];
        }
        let method = if lowerer.is_number(members[0]) {
            lowerer.member_method(method, members[0])
        } else {
            method.clone()
        };
        let truth = test(
            lowerer.types,
            &mut lowerer.builder,
            &method,
            members[0].value,
        );
        Lowered::borrowed(truth)
    })
}
