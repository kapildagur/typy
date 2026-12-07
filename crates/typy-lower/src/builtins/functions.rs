//! What each built-in function lowers to: `abs` as an operation of TyIR, and `print` as
//! the `str` of each value written with the separator and the end.

use typy_check::{Expr, Fill};
use typy_ir::{IntUnaryOperation, RuntimeFunction};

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
