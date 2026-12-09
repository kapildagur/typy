//! What a call of each built-in class lowers to, by the overload of its `__new__` the
//! call takes: `int` of an `int` or of a `str` in a base, and `bool` and `str` of a value
//! of any class.

use typy_check::{Fill, MethodRef};
use typy_ir::RaisingOperation;

use crate::builtins::{Call, texts};
use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

/// The lowering of a call of a built-in class, whose fills are those of the parameters
/// of its `__new__` after `cls`.
type Lowering = fn(&mut Lowerer<'_>, Call<'_>) -> Lowered;

/// Each overload of a built-in class's `__new__`, by the class and the overload's index,
/// with its lowering.
const CLASSES: [(&str, usize, Lowering); 5] = [
    ("int", 0, int),
    ("int", 1, int_of_text),
    ("int", 2, int_of_text),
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
/// CPython gives an `int` back unchanged.
fn int(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    match call.fills[0].indexes() {
        [index] => lowerer.expr(&call.arguments[*index]),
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
        [index] => {
            let argument = &call.arguments[*index];
            let value = lowerer.expr(argument);
            let how = texts::how(lowerer, argument.ty());
            texts::text(lowerer, value, how)
        }
        _ => Lowered::borrowed(lowerer.builder.const_str("")),
    }
}
