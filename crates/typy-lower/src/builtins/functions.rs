//! What each built-in function lowers to: `abs`, `min` and `max` as operations of TyIR,
//! and `print` as the `str` of each value written with the separator and the end.

use typy_check::{Expr, Fill};
use typy_ir::{IntBinaryOperation, IntUnaryOperation, RuntimeFunction};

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
    /// A `str` itself.
    Str,
}

/// Each built-in class whose values `print` writes, with how it writes them.
const TEXTS: [(&str, Text); 4] = [
    ("int", Text::Int),
    ("bool", Text::Bool),
    ("NoneType", Text::None),
    ("str", Text::Str),
];

/// The lowering of a call of a built-in function, with its arguments and what fills
/// each parameter.
type Lowering = fn(&mut Lowerer<'_>, &[Expr], &[Fill]) -> Lowered;

/// Each built-in function with its lowering.
const FUNCTIONS: [(&str, Lowering); 5] = [
    ("print", print),
    ("abs", abs),
    ("len", len),
    ("min", min),
    ("max", max),
];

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

/// Lowers a call of `len` with its argument, a `str`: `str.len` of it, an `int` held
/// inline, as a text has fewer than 2^62 code points, so the frame has nothing to
/// release; with the argument released.
fn len(lowerer: &mut Lowerer<'_>, arguments: &[Expr], fills: &[Fill]) -> Lowered {
    let operand = lowerer.expr(&arguments[fills[0].indexes()[0]]);
    let value = operand.value.expect("a str has a value");
    let result = lowerer.builder.str_len(value);
    operand.release(&mut lowerer.builder);
    Lowered::borrowed(result)
}

/// Lowers a call of `min`: the smallest of its values, as `extreme` gives it.
fn min(lowerer: &mut Lowerer<'_>, arguments: &[Expr], fills: &[Fill]) -> Lowered {
    extreme(lowerer, arguments, fills, IntBinaryOperation::Min)
}

/// Lowers a call of `max`: the largest of its values, as `extreme` gives it.
fn max(lowerer: &mut Lowerer<'_>, arguments: &[Expr], fills: &[Fill]) -> Lowered {
    extreme(lowerer, arguments, fills, IntBinaryOperation::Max)
}

/// Lowers a call of `min` or `max` with `arguments` and what fills its parameters
/// `arg1`, `arg2`, `*args` and `key`: each argument evaluated in order, then `operation`,
/// `int.min` or `int.max`, of the result so far and each value in turn, so the first of
/// equal values is kept, as in CPython. Each partial result is released once used, and
/// the arguments at the end. `key` is `None`, the only value it takes, and changes
/// nothing.
fn extreme(
    lowerer: &mut Lowerer<'_>,
    arguments: &[Expr],
    fills: &[Fill],
    operation: IntBinaryOperation,
) -> Lowered {
    let held = lowerer.held.len();
    let values = lowerer.evaluate_all(arguments);
    lowerer.let_go(held);
    let mut order = fills[..3].iter().flat_map(Fill::indexes);
    let first = order.next().expect("min and max take two values or more");
    let mut result = Lowered {
        owned: false,
        ..values[*first]
    };
    for &index in order {
        let so_far = result.value.expect("an int has a value");
        let value = values[index].value.expect("an int has a value");
        let next = lowerer.builder.int_binary(operation, so_far, value);
        result.release(&mut lowerer.builder);
        result = Lowered::owned(next);
    }
    for value in values {
        value.release(&mut lowerer.builder);
    }
    result
}

/// Lowers a call of `print` with `arguments` and what fills its parameters `values`,
/// `sep` and `end`: each argument evaluated in order, then the `str` of each value
/// written, the separator between two, and the end. A separator or an end of `None` is
/// the default, `" "` or `"\n"`, as in CPython.
fn print(lowerer: &mut Lowerer<'_>, arguments: &[Expr], fills: &[Fill]) -> Lowered {
    let held = lowerer.held.len();
    let values = lowerer.evaluate_all(arguments);
    lowerer.let_go(held);
    let separator = given(&values, &fills[1]);
    let end = given(&values, &fills[2]);
    for (position, &index) in fills[0].indexes().iter().enumerate() {
        if position > 0 {
            write(lowerer, separator, " ");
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
            // The `str` of a `str` is the value itself, released once it is written.
            Text::Str => argument,
        };
        if how != Text::Str {
            argument.release(&mut lowerer.builder);
        }
        let text_value = text.value.expect("a str has a value");
        lowerer
            .builder
            .call_runtime(RuntimeFunction::WriteStdout, vec![text_value]);
        text.release(&mut lowerer.builder);
    }
    write(lowerer, end, "\n");
    for text in [separator, end].into_iter().flatten() {
        text.release(&mut lowerer.builder);
    }
    Lowered::NOTHING
}

/// Returns the `str` given for the parameter `sep` or `end` of `print`, filled by `fill`
/// with one of `values`, or `None` for the parameter's default or a `None` given.
fn given(values: &[Lowered], fill: &Fill) -> Option<Lowered> {
    match fill.indexes() {
        [index] if values[*index].value.is_some() => Some(values[*index]),
        _ => None,
    }
}

/// Writes `text`, a `str` given, or else the constant `default`, to standard output.
fn write(lowerer: &mut Lowerer<'_>, text: Option<Lowered>, default: &str) {
    match text.and_then(|text| text.value) {
        Some(text) => lowerer
            .builder
            .call_runtime(RuntimeFunction::WriteStdout, vec![text]),
        None => lowerer.write(default),
    }
}
