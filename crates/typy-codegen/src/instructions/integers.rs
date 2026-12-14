//! `int` operations that cannot raise: inline when every operand's word holds its value,
//! as LLVM's arithmetic or comparison of the words, and through the runtime's function
//! for the operation otherwise.

use inkwell::IntPredicate;
use inkwell::basic_block::BasicBlock;
use inkwell::intrinsics::Intrinsic;
use inkwell::values::{BasicMetadataValueEnum, BasicValueEnum, IntValue};
use typy_ir::{Comparison, IntBinaryOperation, IntUnaryOperation, Value};

use crate::generator::{BUILT, Generator};
use crate::runtime::{self, Signature};

/// What the inline path of an operation gives: the result's word, and whether the value
/// overflows 63 bits, so the runtime makes it instead.
type Inline<'ctx, 'scope> = &'scope dyn Fn(&Generator<'ctx>) -> (IntValue<'ctx>, IntValue<'ctx>);

/// Generates `int.OPERATION left, right`, such as `int.add`.
pub(super) fn binary(
    generator: &mut Generator<'_>,
    operation: IntBinaryOperation,
    result: Value,
    left: Value,
    right: Value,
) {
    let left = generator.value(left).into_int_value();
    let right = generator.value(right).into_int_value();
    let signature = runtime::int_binary(operation);
    fast_path(
        generator,
        result,
        operation.name(),
        &[left, right],
        &signature,
        &|generator| inline(generator, operation, left, right),
    );
}

/// Generates `int.OPERATION operand`, such as `int.neg`.
pub(super) fn unary(
    generator: &mut Generator<'_>,
    operation: IntUnaryOperation,
    result: Value,
    operand: Value,
) {
    let operand = generator.value(operand).into_int_value();
    let signature = runtime::int_unary(operation);
    fast_path(
        generator,
        result,
        operation.name(),
        &[operand],
        &signature,
        &|generator| inline_unary(generator, operation, operand),
    );
}

/// Generates `int.COMPARISON left, right`, such as `int.lt`. When both words are inline,
/// each is its value shifted left by one, which keeps the order of the values, so LLVM
/// compares the words. Otherwise the runtime's `typy_int_compare` orders the values, and
/// its result is compared with zero in the same way.
pub(super) fn compare(
    generator: &mut Generator<'_>,
    comparison: Comparison,
    result: Value,
    left: Value,
    right: Value,
) {
    let left = generator.value(left).into_int_value();
    let right = generator.value(right).into_int_value();
    let predicate = match comparison {
        Comparison::Eq => IntPredicate::EQ,
        Comparison::Ne => IntPredicate::NE,
        Comparison::Lt => IntPredicate::SLT,
        Comparison::Le => IntPredicate::SLE,
        Comparison::Gt => IntPredicate::SGT,
        Comparison::Ge => IntPredicate::SGE,
    };
    let name = comparison.name();
    let (inline_block, call) = branch(generator, name, &[left, right]);
    let done = generator.block(&format!("int.{name}.done"));
    let builder = &generator.builder;

    builder.position_at_end(inline_block);
    let inline = builder
        .build_int_compare(predicate, left, right, "")
        .expect(BUILT);
    builder.build_unconditional_branch(done).expect(BUILT);

    builder.position_at_end(call);
    let order = generator
        .call(&runtime::INT_COMPARE, &[left.into(), right.into()])
        .expect("the runtime's comparison returns an order")
        .into_int_value();
    let builder = &generator.builder;
    let big = builder
        .build_int_compare(predicate, order, generator.types.half.const_zero(), "")
        .expect(BUILT);
    builder.build_unconditional_branch(done).expect(BUILT);

    builder.position_at_end(done);
    let phi = builder.build_phi(generator.types.bit, "").expect(BUILT);
    phi.add_incoming(&[(&inline, inline_block), (&big, call)]);
    generator.define(result, phi.as_basic_value());
}

/// Generates `int.truth operand`: whether the word is not zero. The word of an inline
/// zero is 0, and a big integer, never zero, is an address with its lowest bit set, so
/// the test needs neither the runtime nor the operand's form.
pub(super) fn truth(generator: &mut Generator<'_>, result: Value, operand: Value) {
    let word = generator.value(operand).into_int_value();
    let zero = generator.types.word.const_zero();
    let truth = generator
        .builder
        .build_int_compare(IntPredicate::NE, word, zero, "")
        .expect(BUILT);
    generator.define(result, truth.into());
}

/// Generates `int.from_bool operand`: the bit widened to a word and shifted left by one,
/// the inline word of 0 or 1.
pub(super) fn from_bool(generator: &mut Generator<'_>, result: Value, operand: Value) {
    let bit = generator.value(operand).into_int_value();
    let word = generator.types.word;
    let builder = &generator.builder;
    let widened = builder.build_int_z_extend(bit, word, "").expect(BUILT);
    let shifted = builder
        .build_left_shift(widened, word.const_int(1, false), "")
        .expect(BUILT);
    generator.define(result, shifted.into());
}

/// Ends the current block with a branch on whether the lowest bit of every word of
/// `operands` is 0, so each word is its value shifted left by one: to the block it
/// returns first, `int.NAME.inline`, when it is, and to the second, `int.NAME.runtime`,
/// when a word is a big integer's.
pub(super) fn branch<'ctx>(
    generator: &Generator<'ctx>,
    name: &str,
    operands: &[IntValue<'ctx>],
) -> (BasicBlock<'ctx>, BasicBlock<'ctx>) {
    let word = generator.types.word;
    let inline_block = generator.block(&format!("int.{name}.inline"));
    let call = generator.block(&format!("int.{name}.runtime"));
    let builder = &generator.builder;
    let tags = operands[1..].iter().fold(operands[0], |tags, &operand| {
        builder.build_or(tags, operand, "").expect(BUILT)
    });
    let tag = builder
        .build_and(tags, word.const_int(1, false), "")
        .expect(BUILT);
    let all_inline = builder
        .build_int_compare(IntPredicate::EQ, tag, word.const_zero(), "")
        .expect(BUILT);
    builder
        .build_conditional_branch(all_inline, inline_block, call)
        .expect(BUILT);
    (inline_block, call)
}

/// Generates the operation `name` on `operands` into `result`. When every word is
/// inline, `inline` gives the result's word from them and whether it overflows 63 bits.
/// A big operand, or a result that overflows, calls the runtime's function `signature`,
/// such as `typy_int_add`.
fn fast_path<'ctx>(
    generator: &mut Generator<'ctx>,
    result: Value,
    name: &str,
    operands: &[IntValue<'ctx>],
    signature: &Signature,
    inline: Inline<'ctx, '_>,
) {
    let word = generator.types.word;
    let (inline_block, call) = branch(generator, name, operands);
    let done = generator.block(&format!("int.{name}.done"));

    generator.builder.position_at_end(inline_block);
    let (value, overflow) = inline(generator);
    let builder = &generator.builder;
    builder
        .build_conditional_branch(overflow, call, done)
        .expect(BUILT);

    builder.position_at_end(call);
    let arguments: Vec<BasicValueEnum<'ctx>> =
        operands.iter().map(|&operand| operand.into()).collect();
    let big = generator
        .call(signature, &arguments)
        .expect("the runtime's int operations return an int");
    let builder = &generator.builder;
    builder.build_unconditional_branch(done).expect(BUILT);

    builder.position_at_end(done);
    let phi = builder.build_phi(word, "").expect(BUILT);
    phi.add_incoming(&[(&value, inline_block), (&big, call)]);
    generator.define(result, phi.as_basic_value());
}

/// Returns the word of `operation` on the inline word `operand`, and whether it overflows
/// 63 bits. The negation of a word is the word of the negation, which overflows only for
/// -2^62. Inverting every bit of a word but the lowest gives the word of `-x - 1`, which
/// is in the inline range whenever `x` is. The absolute value of a word is the word of
/// the absolute value, except for -2^62, whose word is the smallest 64-bit integer, which
/// LLVM's `llvm.abs` leaves negative.
fn inline_unary<'ctx>(
    generator: &Generator<'ctx>,
    operation: IntUnaryOperation,
    operand: IntValue<'ctx>,
) -> (IntValue<'ctx>, IntValue<'ctx>) {
    let word = generator.types.word;
    match operation {
        IntUnaryOperation::Neg => checked(
            generator,
            "llvm.ssub.with.overflow",
            word.const_zero(),
            operand,
        ),
        IntUnaryOperation::Invert => {
            // -2 in 64 bits: every bit but the lowest.
            let mask = word.const_int(u64::MAX - 1, false);
            let value = generator.builder.build_xor(operand, mask, "").expect(BUILT);
            (value, generator.types.bit.const_zero())
        }
        IntUnaryOperation::Abs => {
            // The smallest 64-bit integer gives itself rather than poison.
            let poison = generator.types.bit.const_zero();
            let value =
                intrinsic(generator, "llvm.abs", &[operand.into(), poison.into()]).into_int_value();
            let overflow = generator
                .builder
                .build_int_compare(IntPredicate::SLT, value, word.const_zero(), "")
                .expect(BUILT);
            (value, overflow)
        }
    }
}

/// Returns the word of `operation` on the inline words `left` and `right`, and whether it
/// overflows 63 bits. The sum or the difference of two words is the word of the sum or
/// the difference, and a word times a value is the word of the product, so each fits
/// exactly when LLVM's checked arithmetic does not overflow 64 bits. A bitwise operation
/// on two words is the word of its result, whose lowest bit stays 0, and never
/// overflows; nor does the smaller or the larger of two words, which order as their
/// values do, and which equal values share.
fn inline<'ctx>(
    generator: &Generator<'ctx>,
    operation: IntBinaryOperation,
    left: IntValue<'ctx>,
    right: IntValue<'ctx>,
) -> (IntValue<'ctx>, IntValue<'ctx>) {
    match operation {
        IntBinaryOperation::Add => checked(generator, "llvm.sadd.with.overflow", left, right),
        IntBinaryOperation::Sub => checked(generator, "llvm.ssub.with.overflow", left, right),
        IntBinaryOperation::Mul => {
            let one = generator.types.word.const_int(1, false);
            let value = generator
                .builder
                .build_right_shift(right, one, true, "")
                .expect(BUILT);
            checked(generator, "llvm.smul.with.overflow", left, value)
        }
        IntBinaryOperation::Min | IntBinaryOperation::Max => {
            let name = if operation == IntBinaryOperation::Min {
                "llvm.smin"
            } else {
                "llvm.smax"
            };
            let value = intrinsic(generator, name, &[left.into(), right.into()]).into_int_value();
            (value, generator.types.bit.const_zero())
        }
        // A power has no inline path: the runtime always makes it.
        IntBinaryOperation::Pow => (left, generator.types.bit.const_int(1, false)),
        IntBinaryOperation::And | IntBinaryOperation::Or | IntBinaryOperation::Xor => {
            let builder = &generator.builder;
            let value = match operation {
                IntBinaryOperation::And => builder.build_and(left, right, ""),
                IntBinaryOperation::Or => builder.build_or(left, right, ""),
                _ => builder.build_xor(left, right, ""),
            };
            (value.expect(BUILT), generator.types.bit.const_zero())
        }
    }
}

/// Returns the result of LLVM's checked arithmetic `name` on `left` and `right`, and
/// whether it overflows.
pub(super) fn checked<'ctx>(
    generator: &Generator<'ctx>,
    name: &str,
    left: IntValue<'ctx>,
    right: IntValue<'ctx>,
) -> (IntValue<'ctx>, IntValue<'ctx>) {
    let pair = intrinsic(generator, name, &[left.into(), right.into()]).into_struct_value();
    let [value, overflow] = [0, 1].map(|index| {
        generator
            .builder
            .build_extract_value(pair, index, "")
            .expect(BUILT)
            .into_int_value()
    });
    (value, overflow)
}

/// Returns the result of LLVM's intrinsic `name` over 64-bit words, such as `llvm.smin`,
/// called with `arguments`.
fn intrinsic<'ctx>(
    generator: &Generator<'ctx>,
    name: &str,
    arguments: &[BasicMetadataValueEnum<'ctx>],
) -> BasicValueEnum<'ctx> {
    let word = generator.types.word;
    let declaration = Intrinsic::find(name)
        .and_then(|intrinsic| intrinsic.get_declaration(&generator.module, &[word.into()]))
        .expect("LLVM has the intrinsic for i64");
    generator
        .builder
        .build_call(declaration, arguments, "")
        .expect(BUILT)
        .try_as_basic_value()
        .expect_basic("each intrinsic used returns a value")
}
