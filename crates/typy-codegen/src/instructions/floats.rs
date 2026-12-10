//! `float` values: constants as LLVM's doubles, `float.neg` as its negation, `float.abs`
//! as `llvm.fabs`, and `str.from_float`, whose digits the runtime writes (ADR-0053).

use inkwell::intrinsics::Intrinsic;
use typy_ir::{FloatUnaryOperation, Value};

use crate::generator::{BUILT, Generator};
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
