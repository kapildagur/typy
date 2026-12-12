//! `float` values: constants as LLVM's doubles; `float.add`, `float.sub` and `float.mul`
//! as its arithmetic, rounded to the nearest double; the comparisons as its ordered
//! ones, false when either value is a NaN, but for `float.ne`, unordered, as Python
//! compares, and of a `float` with an `int` as exactly as Python compares them;
//! `float.from_int` as `sitofp` of an inline `int`; `float.truediv` as `fdiv` once the
//! divisor is known not to be zero;
//! `float.neg` as its negation, `float.abs` as `llvm.fabs`; and `str.from_float`, whose
//! digits the runtime writes (ADR-0053).

use inkwell::intrinsics::Intrinsic;
use inkwell::values::{FloatValue, IntValue};
use inkwell::{FloatPredicate, IntPredicate};
use typy_ir::{Comparison, FloatBinaryOperation, FloatUnaryOperation, Successor, Value};

use crate::generator::{BUILT, Generator};
use crate::instructions::flow::Flow;
use crate::runtime::{FLOAT_COMPARE_INT, STR_FROM_FLOAT};

/// Generates `const.float`, the double of the bits `bits`.
pub(super) fn constant(generator: &mut Generator<'_>, result: Value, bits: u64) {
    let value = generator.types.double.const_float(f64::from_bits(bits));
    generator.define(result, value.into());
}

/// Generates `float.OPERATION operand`: LLVM's negation, which turns the sign of zero
/// and of a NaN too, or `llvm.fabs`, which clears it.
pub(super) fn unary(
    generator: &mut Generator<'_>,
    operation: FloatUnaryOperation,
    result: Value,
    operand: Value,
) {
    let operand = generator.value(operand).into_float_value();
    let builder = &generator.builder;
    let value = match operation {
        FloatUnaryOperation::Neg => builder.build_float_neg(operand, "").expect(BUILT),
        FloatUnaryOperation::Abs => {
            let double = generator.types.double;
            let fabs = Intrinsic::find("llvm.fabs")
                .and_then(|intrinsic| {
                    intrinsic.get_declaration(&generator.module, &[double.into()])
                })
                .expect("LLVM has llvm.fabs for doubles");
            builder
                .build_call(fabs, &[operand.into()], "")
                .expect(BUILT)
                .try_as_basic_value()
                .expect_basic("llvm.fabs returns a double")
                .into_float_value()
        }
    };
    generator.define(result, value.into());
}

/// Generates `str.from_float value`, a call of `typy_str_from_float`.
pub(super) fn text(generator: &mut Generator<'_>, result: Value, value: Value) {
    let text = generator
        .call(&STR_FROM_FLOAT, &[generator.value(value)])
        .expect("typy_str_from_float returns a str");
    generator.define(result, text);
}

/// Generates `float.OPERATION left, right`, LLVM's `fadd`, `fsub` or `fmul`.
pub(super) fn binary(
    generator: &mut Generator<'_>,
    operation: FloatBinaryOperation,
    result: Value,
    (left, right): (Value, Value),
) {
    let left = generator.value(left).into_float_value();
    let right = generator.value(right).into_float_value();
    let builder = &generator.builder;
    let value = match operation {
        FloatBinaryOperation::Add => builder.build_float_add(left, right, ""),
        FloatBinaryOperation::Sub => builder.build_float_sub(left, right, ""),
        FloatBinaryOperation::Mul => builder.build_float_mul(left, right, ""),
    };
    generator.define(result, value.expect(BUILT).into());
}

/// Generates `float.COMPARISON left, right`, LLVM's `fcmp` with the predicate that
/// gives Python's answer for a NaN.
pub(super) fn compare(
    generator: &mut Generator<'_>,
    comparison: Comparison,
    result: Value,
    (left, right): (Value, Value),
) {
    let left = generator.value(left).into_float_value();
    let right = generator.value(right).into_float_value();
    let truth = generator
        .builder
        .build_float_compare(predicate(comparison), left, right, "")
        .expect(BUILT);
    generator.define(result, truth.into());
}

/// Returns LLVM's predicate for `comparison` of two doubles: ordered, so false of a NaN,
/// but for `!=`, unordered, so true of one, as Python compares.
const fn predicate(comparison: Comparison) -> FloatPredicate {
    match comparison {
        Comparison::Eq => FloatPredicate::OEQ,
        Comparison::Ne => FloatPredicate::UNE,
        Comparison::Lt => FloatPredicate::OLT,
        Comparison::Le => FloatPredicate::OLE,
        Comparison::Gt => FloatPredicate::OGT,
        Comparison::Ge => FloatPredicate::OGE,
    }
}

/// Generates `float.COMPARISON_int left, right` of a `float` and an `int`. An inline
/// `int` of 53 bits or fewer converts to a double exactly, so LLVM compares the
/// doubles; another goes to the runtime's `typy_float_compare_int`, whose order, 2 for
/// a NaN, is tested so that a NaN holds only `!=`.
pub(super) fn compare_int(
    generator: &mut Generator<'_>,
    comparison: Comparison,
    result: Value,
    (left, right): (Value, Value),
) {
    let float = generator.value(left).into_float_value();
    let word = generator.value(right).into_int_value();
    let name = comparison.name();
    let exact = generator.block(&format!("float.{name}_int.exact"));
    let call = generator.block(&format!("float.{name}_int.runtime"));
    let done = generator.block(&format!("float.{name}_int.done"));
    let types = &generator.types;
    let (one, limit) = (
        types.word.const_int(1, false),
        types.word.const_int(1 << 54, false),
    );
    let builder = &generator.builder;
    let tag = builder.build_and(word, one, "").expect(BUILT);
    let inline = builder
        .build_int_compare(IntPredicate::EQ, tag, types.word.const_zero(), "")
        .expect(BUILT);
    let value = builder.build_right_shift(word, one, true, "").expect(BUILT);
    let biased = builder
        .build_int_add(value, types.word.const_int(1 << 53, false), "")
        .expect(BUILT);
    let small = builder
        .build_int_compare(IntPredicate::ULE, biased, limit, "")
        .expect(BUILT);
    let fast = builder.build_and(inline, small, "").expect(BUILT);
    builder
        .build_conditional_branch(fast, exact, call)
        .expect(BUILT);

    builder.position_at_end(exact);
    let converted = builder
        .build_signed_int_to_float(value, types.double, "")
        .expect(BUILT);
    let inline_truth = builder
        .build_float_compare(predicate(comparison), float, converted, "")
        .expect(BUILT);
    builder.build_unconditional_branch(done).expect(BUILT);

    builder.position_at_end(call);
    let order = generator
        .call(&FLOAT_COMPARE_INT, &[float.into(), word.into()])
        .expect("the runtime's comparison returns an order")
        .into_int_value();
    let half = generator.types.half;
    let (test, against) = match comparison {
        Comparison::Eq => (IntPredicate::EQ, 0),
        Comparison::Ne => (IntPredicate::NE, 0),
        Comparison::Lt => (IntPredicate::EQ, u64::from(u32::MAX)),
        Comparison::Le => (IntPredicate::SLE, 0),
        Comparison::Gt => (IntPredicate::EQ, 1),
        Comparison::Ge => (IntPredicate::ULE, 1),
    };
    let builder = &generator.builder;
    let runtime_truth = builder
        .build_int_compare(test, order, half.const_int(against, false), "")
        .expect(BUILT);
    builder.build_unconditional_branch(done).expect(BUILT);

    builder.position_at_end(done);
    let phi = builder.build_phi(generator.types.bit, "").expect(BUILT);
    phi.add_incoming(&[(&inline_truth, exact), (&runtime_truth, call)]);
    generator.define(result, phi.as_basic_value());
}

/// Generates the inline path of `float.from_int` of `word`: an inline `int` converts with
/// LLVM's `sitofp`, which rounds a value past 53 bits to the nearest double, a tie to the
/// even one, as Python does; the builder is left in the block that calls the runtime for
/// a big one, which may raise.
pub(super) fn inline_conversion<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    word: IntValue<'ctx>,
    ok: &Successor,
) {
    let convert = generator.block("float.from_int.inline");
    let call = generator.block("float.from_int.runtime");
    let types = &generator.types;
    let one = types.word.const_int(1, false);
    let builder = &generator.builder;
    let tag = builder.build_and(word, one, "").expect(BUILT);
    let inline = builder
        .build_int_compare(IntPredicate::EQ, tag, types.word.const_zero(), "")
        .expect(BUILT);
    builder
        .build_conditional_branch(inline, convert, call)
        .expect(BUILT);
    builder.position_at_end(convert);
    let value = builder.build_right_shift(word, one, true, "").expect(BUILT);
    let converted = builder
        .build_signed_int_to_float(value, types.double, "")
        .expect(BUILT);
    let done = flow.enter_given(generator, ok, &[converted.into()]);
    let builder = &generator.builder;
    builder.build_unconditional_branch(done).expect(BUILT);
    builder.position_at_end(call);
}

/// Generates the inline path of `float.truediv` of `left` and `right`: when the divisor
/// is not zero, LLVM's `fdiv` gives the quotient to the block of `ok`; the builder is
/// left in the block that calls the runtime, which raises for a divisor of zero.
pub(super) fn inline_division<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    (left, right): (FloatValue<'ctx>, FloatValue<'ctx>),
    ok: &Successor,
) {
    let divide = generator.block("float.truediv.divide");
    let call = generator.block("float.truediv.runtime");
    let zero = generator.types.double.const_zero();
    let builder = &generator.builder;
    let by_zero = builder
        .build_float_compare(FloatPredicate::OEQ, right, zero, "")
        .expect(BUILT);
    builder
        .build_conditional_branch(by_zero, call, divide)
        .expect(BUILT);
    builder.position_at_end(divide);
    let quotient = builder.build_float_div(left, right, "").expect(BUILT);
    let done = flow.enter_given(generator, ok, &[quotient.into()]);
    let builder = &generator.builder;
    builder.build_unconditional_branch(done).expect(BUILT);
    builder.position_at_end(call);
}

/// Generates the inline path of `int.truediv` of the words `left` and `right`: when both
/// are inline and of 53 bits or fewer, and the divisor is not zero, each converts to a
/// double exactly, so LLVM's `fdiv` rounds the quotient as the exact one would round, and
/// gives it to the block of `ok`; the builder is left in the block that calls the
/// runtime for the rest.
pub(super) fn inline_int_division<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    (left, right): (IntValue<'ctx>, IntValue<'ctx>),
    ok: &Successor,
) {
    let divide = generator.block("int.truediv.inline");
    let call = generator.block("int.truediv.runtime");
    let types = &generator.types;
    let word = types.word;
    let one = word.const_int(1, false);
    let builder = &generator.builder;
    let mut fast = types.bit.const_int(1, false);
    let mut values = Vec::new();
    for operand in [left, right] {
        let tag = builder.build_and(operand, one, "").expect(BUILT);
        let inline = builder
            .build_int_compare(IntPredicate::EQ, tag, word.const_zero(), "")
            .expect(BUILT);
        let value = builder
            .build_right_shift(operand, one, true, "")
            .expect(BUILT);
        let biased = builder
            .build_int_add(value, word.const_int(1 << 53, false), "")
            .expect(BUILT);
        let small = builder
            .build_int_compare(
                IntPredicate::ULE,
                biased,
                word.const_int(1 << 54, false),
                "",
            )
            .expect(BUILT);
        fast = builder.build_and(fast, inline, "").expect(BUILT);
        fast = builder.build_and(fast, small, "").expect(BUILT);
        values.push(value);
    }
    let not_zero = builder
        .build_int_compare(IntPredicate::NE, right, word.const_zero(), "")
        .expect(BUILT);
    fast = builder.build_and(fast, not_zero, "").expect(BUILT);
    builder
        .build_conditional_branch(fast, divide, call)
        .expect(BUILT);
    builder.position_at_end(divide);
    let [dividend, divisor] = [values[0], values[1]].map(|value| {
        builder
            .build_signed_int_to_float(value, types.double, "")
            .expect(BUILT)
    });
    let quotient = builder.build_float_div(dividend, divisor, "").expect(BUILT);
    let done = flow.enter_given(generator, ok, &[quotient.into()]);
    let builder = &generator.builder;
    builder.build_unconditional_branch(done).expect(BUILT);
    builder.position_at_end(call);
}
