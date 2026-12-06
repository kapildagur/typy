//! What each built-in method and function lowers to: an operation of TyIR, or, for
//! `print`, the `str` of each value written with the separator and the end.

use typy_check::{Expr, Fill, MethodRef};
use typy_ir::{FunctionBuilder, IntBinaryOperation, IntUnaryOperation, RuntimeFunction, Value};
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

/// Each built-in method, by its class, its name and whether it is reached reflected,
/// with the `int` operation it lowers to.
const METHODS: [(&str, &str, bool, IntBinaryOperation); 6] = [
    ("int", "__add__", false, IntBinaryOperation::Add),
    ("int", "__sub__", false, IntBinaryOperation::Sub),
    ("int", "__mul__", false, IntBinaryOperation::Mul),
    ("int", "__and__", false, IntBinaryOperation::And),
    ("int", "__or__", false, IntBinaryOperation::Or),
    ("int", "__xor__", false, IntBinaryOperation::Xor),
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
/// argument `right`, owned by the frame.
pub(crate) fn method(
    types: &TypeTable,
    builder: &mut FunctionBuilder,
    method: &MethodRef,
    reflected: bool,
    (left, right): (Value, Value),
) -> Value {
    let class = types.class(method.class).name();
    let key = (class, method.name.as_str(), reflected);
    let &(.., operation) = METHODS
        .iter()
        .find(|&&(owner, name, way, _)| (owner, name, way) == key)
        .expect("the stubs declare only methods the lowering implements");
    builder.int_binary(operation, left, right)
}

/// The lowering of a call of a built-in function, with its arguments and what fills
/// each parameter.
type Lowering = fn(&mut Lowerer<'_>, &[Expr], &[Fill]) -> Lowered;

/// Each built-in function with its lowering.
const FUNCTIONS: [(&str, Lowering); 1] = [("print", print)];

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
