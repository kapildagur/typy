//! `int.add`: inline when both words hold their values, through LLVM's checked
//! addition, and the runtime's otherwise.

use inkwell::IntPredicate;
use inkwell::intrinsics::Intrinsic;
use typy_ir::Value;

use crate::generator::{BUILT, Generator};
use crate::runtime::INT_ADD;

/// Generates `int.add left, right`. When the lowest bit of both words is 0, the words are
/// the values shifted left by one, so their sum is the sum shifted, and it fits in 63 bits
/// exactly when the addition of the words does not overflow 64. Any other case calls
/// `typy_int_add`.
pub(super) fn add(generator: &mut Generator<'_>, result: Value, left: Value, right: Value) {
    let word = generator.types.word;
    let left = generator.value(left).into_int_value();
    let right = generator.value(right).into_int_value();
    let inline = generator.block("int.add.inline");
    let call = generator.block("int.add.runtime");
    let done = generator.block("int.add.done");
    let builder = &generator.builder;

    let tags = builder.build_or(left, right, "").expect(BUILT);
    let tag = builder
        .build_and(tags, word.const_int(1, false), "")
        .expect(BUILT);
    let both_inline = builder
        .build_int_compare(IntPredicate::EQ, tag, word.const_zero(), "")
        .expect(BUILT);
    builder
        .build_conditional_branch(both_inline, inline, call)
        .expect(BUILT);

    builder.position_at_end(inline);
    let checked = Intrinsic::find("llvm.sadd.with.overflow")
        .and_then(|intrinsic| intrinsic.get_declaration(&generator.module, &[word.into()]))
        .expect("LLVM has llvm.sadd.with.overflow for i64");
    let pair = builder
        .build_call(checked, &[left.into(), right.into()], "")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("the intrinsic returns the sum and the overflow")
        .into_struct_value();
    let [sum, overflow] = [0, 1].map(|index| {
        builder
            .build_extract_value(pair, index, "")
            .expect(BUILT)
            .into_int_value()
    });
    builder
        .build_conditional_branch(overflow, call, done)
        .expect(BUILT);

    builder.position_at_end(call);
    let big = generator
        .call(&INT_ADD, &[left.into(), right.into()])
        .expect("typy_int_add returns an int");
    let builder = &generator.builder;
    builder.build_unconditional_branch(done).expect(BUILT);

    builder.position_at_end(done);
    let phi = builder.build_phi(word, "").expect(BUILT);
    phi.add_incoming(&[(&sum, inline), (&big, call)]);
    generator.define(result, phi.as_basic_value());
}
