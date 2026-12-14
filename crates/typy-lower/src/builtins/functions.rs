//! What each built-in function lowers to: `abs`, and `min` and `max` of `int` values, as
//! operations of TyIR, `min` and `max` of `str` values as comparisons and branches,
//! `repr` as the text of its argument, and `print` as the `str` of each value written with
//! the separator and the end.

use typy_check::{Expr, Fill};
use typy_ir::{
    Comparison, FloatUnaryOperation, FunctionBuilder, IntBinaryOperation, IntUnaryOperation,
    RaisingOperation, RuntimeFunction, Successor, Terminator, Ty, Value,
};

use crate::builtins::texts::{self, Text};
use crate::lowerer::Lowerer;
use crate::ownership::Lowered;
use crate::places::union_of;

/// A call of a built-in function: its arguments, what fills each parameter, and the byte
/// of the source it is written at, which an operation that may raise names.
#[derive(Clone, Copy)]
pub(crate) struct Call<'tree> {
    pub(crate) arguments: &'tree [Expr],
    pub(crate) fills: &'tree [Fill],
    pub(crate) at: u32,
}

impl<'tree> Call<'tree> {
    /// Returns the argument that fills the parameter `parameter`, of one argument.
    fn argument(&self, parameter: usize) -> &'tree Expr {
        &self.arguments[self.fills[parameter].indexes()[0]]
    }
}

/// The lowering of a call of a built-in function.
type Lowering = fn(&mut Lowerer<'_>, Call<'_>) -> Lowered;

/// Each built-in function with its lowering.
const FUNCTIONS: [(&str, Lowering); 8] = [
    ("print", print),
    ("abs", abs),
    ("len", len),
    ("min", min),
    ("max", max),
    ("ord", ord),
    ("chr", chr),
    ("repr", repr),
];

/// Lowers `call`, a call of the built-in function `name`.
pub(crate) fn call(lowerer: &mut Lowerer<'_>, name: &str, call: Call<'_>) -> Lowered {
    let &(_, lowering) = FUNCTIONS
        .iter()
        .find(|(function, _)| *function == name)
        .expect("the stubs declare only functions the lowering implements");
    lowering(lowerer, call)
}

/// Lowers a call of `abs` with its argument, which fills its one parameter: `float.abs` of
/// a `float`, or `int.abs` of an `int`, owned by the frame, with the argument released.
fn abs(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    let operand = lowerer.expr(call.argument(0));
    let result = lowerer.each_member(&[operand], &mut |lowerer, members| {
        let value = lowerer
            .as_int(members[0])
            .value
            .expect("a number has a value");
        if *lowerer.builder.ty(value) == Ty::Float {
            let result = lowerer.builder.float_unary(FloatUnaryOperation::Abs, value);
            return Lowered::borrowed(result);
        }
        Lowered::owned(lowerer.builder.int_unary(IntUnaryOperation::Abs, value))
    });
    operand.release(&mut lowerer.builder);
    result
}

/// Lowers a call of `len` with its argument, a `str`: `str.len` of it, an `int` held
/// inline, as a text has fewer than 2^62 code points, so the frame has nothing to
/// release; with the argument released.
fn len(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    let operand = lowerer.expr(call.argument(0));
    let value = operand.value.expect("a str has a value");
    let result = lowerer.builder.str_len(value);
    operand.release(&mut lowerer.builder);
    Lowered::borrowed(result)
}

/// Lowers a call of `ord` with its argument, a `str`: `str.ord` of it, which may raise,
/// with the argument held until it gives its `int`, then released.
fn ord(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    converted(lowerer, call, RaisingOperation::StrOrd)
}

/// Lowers a call of `chr` with its argument, an `int`: `str.chr` of it, which may raise.
fn chr(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    converted(lowerer, call, RaisingOperation::StrChr)
}

/// Lowers a call of `repr` with its argument, a value of any class: the text `repr()`
/// gives, with the argument released.
fn repr(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    texts::of(lowerer, call.argument(0), call.at, texts::repr)
}

/// Lowers `operation` of the one argument of `call`, which may raise: the argument held
/// until the operation gives its result, so a path that raises releases it, then
/// released.
fn converted(lowerer: &mut Lowerer<'_>, call: Call<'_>, operation: RaisingOperation) -> Lowered {
    let held = lowerer.held.len();
    let operand = lowerer.expr(call.argument(0));
    lowerer.hold(operand);
    let value = operand.value.expect("an int or a str has a value");
    let result = lowerer.raising(operation, vec![value], call.at);
    lowerer.let_go(held);
    operand.release(&mut lowerer.builder);
    result
}

/// Lowers a call of `min`: the smallest of its values, as `extreme` gives it.
fn min(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    extreme(lowerer, call, (IntBinaryOperation::Min, Comparison::Lt))
}

/// Lowers a call of `max`: the largest of its values, as `extreme` gives it.
fn max(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    extreme(lowerer, call, (IntBinaryOperation::Max, Comparison::Gt))
}

/// Lowers a call of `min` or `max` with its arguments and what fills its parameters
/// `arg1`, `arg2`, `*args` and `key`: each argument evaluated in order, then the values
/// taken in turn, by `operation`, `int.min` or `int.max`, for `int` values, and by
/// `comparison`, `str.lt` or `str.gt`, for `str` values; the first of equal values is
/// kept, as in CPython. The arguments are released at the end. `key` is `None`, the only
/// value it takes, and changes nothing.
fn extreme(
    lowerer: &mut Lowerer<'_>,
    call: Call<'_>,
    (operation, comparison): (IntBinaryOperation, Comparison),
) -> Lowered {
    let held = lowerer.held.len();
    let values = lowerer.evaluate_all(call.arguments);
    lowerer.let_go(held);
    let order: Vec<usize> = call.fills[..3]
        .iter()
        .flat_map(Fill::indexes)
        .copied()
        .collect();
    let held: Vec<Ty> = order
        .iter()
        .map(|&index| {
            let value = values[index].value.expect("a value of min or max exists");
            lowerer.builder.ty(value).clone()
        })
        .collect();
    let all = |wanted: &Ty| held.iter().all(|ty| ty == wanted);
    let result = match texts::how(lowerer, call.arguments[order[0]].ty()) {
        _ if all(&Ty::Int) => folded(lowerer, &values, &order, operation),
        _ if all(&Ty::Float) => {
            let compare = FunctionBuilder::float_compare;
            chosen(lowerer, &values, &order, (comparison, compare))
        }
        Text::Str => chosen(
            lowerer,
            &values,
            &order,
            (comparison, FunctionBuilder::str_compare),
        ),
        _ => numbers(lowerer, &values, &order, comparison),
    };
    for value in values {
        value.release(&mut lowerer.builder);
    }
    result
}

/// Returns the one of the numbers `values`, in `order`, `int` and `float` values of
/// `min` or `max` of a `float` an `int` reaches, that `comparison` chooses, as `chosen`
/// chooses: each value made a union of an `int` and a `float`, compared exactly, and
/// the one kept joined, so `min(1, 2.5)` is the `int` 1, as in CPython. The value
/// chosen is retained, as the frame releases the arguments after.
fn numbers(
    lowerer: &mut Lowerer<'_>,
    values: &[Lowered],
    order: &[usize],
    comparison: Comparison,
) -> Lowered {
    let types: Vec<Ty> = order
        .iter()
        .map(|&index| {
            let value = values[index].value.expect("a number has a value");
            lowerer.builder.ty(value).clone()
        })
        .collect();
    let union = union_of(&types);
    // The arguments stay the frame's, which releases them after; a union made here is
    // released once the value chosen is retained.
    let widened: Vec<Lowered> = order
        .iter()
        .map(|&index| {
            let borrowed = Lowered {
                owned: false,
                ..values[index]
            };
            lowerer.widened(borrowed, &union)
        })
        .collect();
    let wrapped: Vec<Value> = widened
        .iter()
        .map(|widened| widened.value.expect("a number has a value"))
        .collect();
    let mut so_far = wrapped[0];
    for &value in &wrapped[1..] {
        let pair = (Lowered::borrowed(value), Lowered::borrowed(so_far));
        let better = lowerer.compare_numbers(comparison, pair);
        let builder = &mut lowerer.builder;
        let (take, _) = builder.add_block(&[]);
        let (keep, _) = builder.add_block(&[]);
        let (join, parameters) = builder.add_block(std::slice::from_ref(&union));
        builder.terminate(Terminator::Branch {
            condition: better.value.expect("a comparison gives a bool"),
            then: Successor::new(take, Vec::new()),
            otherwise: Successor::new(keep, Vec::new()),
        });
        for (block, kept) in [(take, value), (keep, so_far)] {
            builder.switch_to(block);
            builder.terminate(Terminator::Jump(Successor::new(join, vec![kept])));
        }
        builder.switch_to(join);
        so_far = parameters[0];
    }
    lowerer.retain(so_far);
    for made in widened {
        made.release(&mut lowerer.builder);
    }
    lowerer.owning(so_far)
}

/// Returns `operation`, `int.min` or `int.max`, of the result so far and each of the
/// `int` values `values` in `order`, each partial result released once used.
fn folded(
    lowerer: &mut Lowerer<'_>,
    values: &[Lowered],
    order: &[usize],
    operation: IntBinaryOperation,
) -> Lowered {
    let mut result = Lowered {
        owned: false,
        ..values[order[0]]
    };
    for &index in &order[1..] {
        let so_far = result.value.expect("an int has a value");
        let value = values[index].value.expect("an int has a value");
        let next = lowerer.builder.int_binary(operation, so_far, value);
        result.release(&mut lowerer.builder);
        result = Lowered::owned(next);
    }
    result
}

/// How two values of `min` or `max` are compared: `str.lt` or `str.gt`, or `float.lt` or
/// `float.gt`.
type Compare = fn(&mut FunctionBuilder, Comparison, Value, Value) -> Value;

/// Returns the one of the `str` or `float` values `values`, in `order`, that the
/// comparison chooses: each value in turn takes the place of the one chosen so far when
/// `str.lt` or `str.gt`, or the `float` one, of the two holds, through a block that joins
/// the one kept, so a NaN chosen first stays chosen, as in CPython. A `str` chosen is
/// retained, as the frame releases the arguments after.
fn chosen(
    lowerer: &mut Lowerer<'_>,
    values: &[Lowered],
    order: &[usize],
    (comparison, compare): (Comparison, Compare),
) -> Lowered {
    let value_of = |index: usize| values[index].value.expect("a str or a float has a value");
    let mut so_far = value_of(order[0]);
    let ty = lowerer.builder.ty(so_far).clone();
    for &index in &order[1..] {
        let value = value_of(index);
        let builder = &mut lowerer.builder;
        let better = compare(builder, comparison, value, so_far);
        let (take, _) = builder.add_block(&[]);
        let (keep, _) = builder.add_block(&[]);
        let (join, parameters) = builder.add_block(std::slice::from_ref(&ty));
        builder.terminate(Terminator::Branch {
            condition: better,
            then: Successor::new(take, Vec::new()),
            otherwise: Successor::new(keep, Vec::new()),
        });
        for (block, kept) in [(take, value), (keep, so_far)] {
            builder.switch_to(block);
            builder.terminate(Terminator::Jump(Successor::new(join, vec![kept])));
        }
        builder.switch_to(join);
        so_far = parameters[0];
    }
    lowerer.retain(so_far);
    lowerer.owning(so_far)
}

/// Lowers a call of `print` with its arguments and what fills its parameters `values`,
/// `sep` and `end`: each argument evaluated in order, then the `str` of each value
/// written, the separator between two, and the end. A separator or an end of `None` is
/// the default, `" "` or `"\n"`, as in CPython. A `str` the program gives is written by
/// `str.write`, which raises `UnicodeEncodeError` for a lone surrogate; every argument
/// not yet released stays held until then, so that path releases it.
fn print(lowerer: &mut Lowerer<'_>, call: Call<'_>) -> Lowered {
    let held = lowerer.held.len();
    let values = lowerer.evaluate_all(call.arguments);
    let separator = given(&values, &call.fills[1]);
    let end = given(&values, &call.fills[2]);
    for (position, &index) in call.fills[0].indexes().iter().enumerate() {
        if position > 0 {
            write(lowerer, separator, " ", call.at);
        }
        let argument = values[index];
        let how = texts::how(lowerer, call.arguments[index].ty());
        if how == Text::Str {
            write(lowerer, Some(argument), "", call.at);
            argument.release(&mut lowerer.builder);
        } else {
            let text = texts::text(lowerer, argument, how, call.at);
            let text_value = text.value.expect("a str has a value");
            lowerer
                .builder
                .call_runtime(RuntimeFunction::WriteStdout, vec![text_value]);
            text.release(&mut lowerer.builder);
        }
        lowerer.held[held + index] = Lowered::NOTHING;
    }
    write(lowerer, end, "\n", call.at);
    lowerer.let_go(held);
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

/// Writes `text`, a `str` the program gives, by `str.write`, which may raise, at the call
/// written at the byte `at`; or else the constant `default`, which holds no surrogate.
fn write(lowerer: &mut Lowerer<'_>, text: Option<Lowered>, default: &str, at: u32) {
    match text.and_then(|text| text.value) {
        Some(text) => {
            lowerer.raising(RaisingOperation::StrWrite, vec![text], at);
        }
        None => lowerer.write(default),
    }
}
