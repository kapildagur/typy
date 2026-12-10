//! `float` values: constants as LLVM's doubles; `float.add`, `float.sub` and `float.mul`
//! as its arithmetic, rounded to the nearest double; the comparisons as its ordered
//! ones, false when either value is a NaN, but for `float.ne`, unordered, as Python
//! compares; `float.truediv` as `fdiv` once the divisor is known not to be zero;
//! `float.neg` as its negation, `float.abs` as `llvm.fabs`; and `str.from_float`, whose
//! digits the runtime writes (ADR-0053).

use inkwell::FloatPredicate;
use inkwell::intrinsics::Intrinsic;
use inkwell::values::FloatValue;
use typy_ir::{Comparison, FloatBinaryOperation, FloatUnaryOperation, Successor, Value};

use crate::generator::{BUILT, Generator};
use crate::instructions::flow::Flow;
use crate::runtime::STR_FROM_FLOAT;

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
    let predicate = match comparison {
        Comparison::Eq => FloatPredicate::OEQ,
        Comparison::Ne => FloatPredicate::UNE,
        Comparison::Lt => FloatPredicate::OLT,
        Comparison::Le => FloatPredicate::OLE,
        Comparison::Gt => FloatPredicate::OGT,
        Comparison::Ge => FloatPredicate::OGE,
    };
    let left = generator.value(left).into_float_value();
    let right = generator.value(right).into_float_value();
    let truth = generator
        .builder
        .build_float_compare(predicate, left, right, "")
        .expect(BUILT);
    generator.define(result, truth.into());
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
