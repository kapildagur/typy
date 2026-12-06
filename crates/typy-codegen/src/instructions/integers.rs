//! `int` operations that cannot raise: inline when both words hold their values, as
//! LLVM's arithmetic on the words, and through the runtime's function for the operation
//! otherwise.

use inkwell::IntPredicate;
use inkwell::intrinsics::Intrinsic;
use inkwell::values::IntValue;
use typy_ir::{IntOperation, Value};

use crate::generator::{BUILT, Generator};
use crate::runtime;

/// Generates `int.OPERATION left, right`. When the lowest bit of both words is 0, each
/// word is its value shifted left by one, and `inline` gives the result's word from them
/// and whether it overflows 63 bits. A big operand, or a result that overflows, calls the
/// runtime's function for the operation, such as `typy_int_add`.
pub(super) fn binary(
    generator: &mut Generator<'_>,
    operation: IntOperation,
    result: Value,
    left: Value,
    right: Value,
) {
    let word = generator.types.word;
    let left = generator.value(left).into_int_value();
    let right = generator.value(right).into_int_value();
    let name = operation.name();
    let inline_block = generator.block(&format!("int.{name}.inline"));
    let call = generator.block(&format!("int.{name}.runtime"));
    let done = generator.block(&format!("int.{name}.done"));
    let builder = &generator.builder;

    let tags = builder.build_or(left, right, "").expect(BUILT);
    let tag = builder
        .build_and(tags, word.const_int(1, false), "")
        .expect(BUILT);
    let both_inline = builder
        .build_int_compare(IntPredicate::EQ, tag, word.const_zero(), "")
        .expect(BUILT);
    builder
        .build_conditional_branch(both_inline, inline_block, call)
        .expect(BUILT);

    builder.position_at_end(inline_block);
    let (value, overflow) = inline(generator, operation, left, right);
    let builder = &generator.builder;
    builder
        .build_conditional_branch(overflow, call, done)
        .expect(BUILT);

    builder.position_at_end(call);
    let big = generator
        .call(
            &runtime::int_binary(operation),
            &[left.into(), right.into()],
        )
        .expect("the runtime's int operations return an int");
    let builder = &generator.builder;
    builder.build_unconditional_branch(done).expect(BUILT);

    builder.position_at_end(done);
    let phi = builder.build_phi(word, "").expect(BUILT);
    phi.add_incoming(&[(&value, inline_block), (&big, call)]);
    generator.define(result, phi.as_basic_value());
}

/// Returns the word of `operation` on the inline words `left` and `right`, and whether it
/// overflows 63 bits. The sum or the difference of two words is the word of the sum or
/// the difference, and a word times a value is the word of the product, so each fits
/// exactly when LLVM's checked arithmetic does not overflow 64 bits. A bitwise operation
/// on two words is the word of its result, whose lowest bit stays 0, and never
/// overflows.
fn inline<'ctx>(
    generator: &Generator<'ctx>,
    operation: IntOperation,
    left: IntValue<'ctx>,
    right: IntValue<'ctx>,
) -> (IntValue<'ctx>, IntValue<'ctx>) {
    match operation {
        IntOperation::Add => checked(generator, "llvm.sadd.with.overflow", left, right),
        IntOperation::Sub => checked(generator, "llvm.ssub.with.overflow", left, right),
        IntOperation::Mul => {
            let one = generator.types.word.const_int(1, false);
            let value = generator
                .builder
                .build_right_shift(right, one, true, "")
                .expect(BUILT);
            checked(generator, "llvm.smul.with.overflow", left, value)
        }
        IntOperation::And | IntOperation::Or | IntOperation::Xor => {
            let builder = &generator.builder;
            let value = match operation {
                IntOperation::And => builder.build_and(left, right, ""),
                IntOperation::Or => builder.build_or(left, right, ""),
                _ => builder.build_xor(left, right, ""),
            };
            (value.expect(BUILT), generator.types.bit.const_zero())
        }
    }
}

/// Returns the result of LLVM's checked arithmetic `intrinsic` on `left` and `right`, and
/// whether it overflows.
fn checked<'ctx>(
    generator: &Generator<'ctx>,
    intrinsic: &str,
    left: IntValue<'ctx>,
    right: IntValue<'ctx>,
) -> (IntValue<'ctx>, IntValue<'ctx>) {
    let word = generator.types.word;
    let builder = &generator.builder;
    let declaration = Intrinsic::find(intrinsic)
        .and_then(|intrinsic| intrinsic.get_declaration(&generator.module, &[word.into()]))
        .expect("LLVM has its checked arithmetic for i64");
    let pair = builder
        .build_call(declaration, &[left.into(), right.into()], "")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("the intrinsic returns the result and the overflow")
        .into_struct_value();
    let [value, overflow] = [0, 1].map(|index| {
        builder
            .build_extract_value(pair, index, "")
            .expect(BUILT)
            .into_int_value()
    });
    (value, overflow)
}
