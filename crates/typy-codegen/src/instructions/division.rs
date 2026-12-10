//! The inline path of `int.floordiv` and `int.mod`, which may raise: when both words are
//! inline and the divisor is not zero, LLVM divides the words. A word is its value
//! shifted left by one, so the truncated quotient of two words is that of their values,
//! and the remainder of two words is the word of their remainder. A remainder that is
//! not zero and whose sign differs from the divisor's moves the quotient down by one and
//! the remainder up by the divisor, rounding towards negative infinity as Python does.
//! A word is never -1, so the division never overflows 64 bits; only the quotient 2^62,
//! of -2^62 // -1, overflows 63 bits. It, a divisor of zero and the big integers go to
//! the runtime.

use inkwell::IntPredicate;
use inkwell::values::IntValue;
use typy_ir::{RaisingOperation, Successor};

use crate::generator::{BUILT, Generator};
use crate::instructions::flow::Flow;
use crate::instructions::integers::{branch, checked};

/// Generates the inline path of `operation`, `int.floordiv` or `int.mod`, of the words
/// `left` and `right`, whose result goes to the block of `ok`; the builder is left in the
/// block that calls the runtime for the rest.
pub(super) fn inline_path<'ctx>(
    generator: &mut Generator<'ctx>,
    flow: &Flow<'ctx>,
    operation: RaisingOperation,
    (left, right): (IntValue<'ctx>, IntValue<'ctx>),
    ok: &Successor,
) {
    let name = match operation {
        RaisingOperation::IntFloordiv => "floordiv",
        _ => "mod",
    };
    let word = generator.types.word;
    let (inline_block, call) = branch(generator, name, &[left, right]);
    let divide = generator.block(&format!("int.{name}.divide"));
    let builder = &generator.builder;
    builder.position_at_end(inline_block);
    let by_zero = builder
        .build_int_compare(IntPredicate::EQ, right, word.const_zero(), "")
        .expect(BUILT);
    builder
        .build_conditional_branch(by_zero, call, divide)
        .expect(BUILT);

    builder.position_at_end(divide);
    let quotient = builder.build_int_signed_div(left, right, "").expect(BUILT);
    let remainder = builder.build_int_signed_rem(left, right, "").expect(BUILT);
    let inexact = builder
        .build_int_compare(IntPredicate::NE, remainder, word.const_zero(), "")
        .expect(BUILT);
    let signs = builder.build_xor(remainder, right, "").expect(BUILT);
    let differ = builder
        .build_int_compare(IntPredicate::SLT, signs, word.const_zero(), "")
        .expect(BUILT);
    let adjust = builder.build_and(inexact, differ, "").expect(BUILT);
    let (value, overflow) = if operation == RaisingOperation::IntFloordiv {
        let down = builder.build_int_z_extend(adjust, word, "").expect(BUILT);
        let floor = builder.build_int_sub(quotient, down, "").expect(BUILT);
        checked(generator, "llvm.sadd.with.overflow", floor, floor)
    } else {
        let up = builder.build_int_add(remainder, right, "").expect(BUILT);
        let value = builder
            .build_select(adjust, up, remainder, "")
            .expect(BUILT)
            .into_int_value();
        (value, generator.types.bit.const_zero())
    };
    let done = flow.enter_given(generator, ok, &[value.into()]);
    let builder = &generator.builder;
    builder
        .build_conditional_branch(overflow, call, done)
        .expect(BUILT);
    builder.position_at_end(call);
}
