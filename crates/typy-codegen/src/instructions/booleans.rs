//! Operations that give a `bool`, a bit: `bool.not`, the other value, which LLVM gives as
//! the bit's `xor` with true, and `identical`, whether two values are one object.

use inkwell::IntPredicate;
use inkwell::values::{BasicValueEnum, IntValue};
use typy_ir::Value;

use crate::generator::{BUILT, Generator};

/// Generates `bool.not operand`.
pub(super) fn not(generator: &mut Generator<'_>, result: Value, operand: Value) {
    let bit = generator.value(operand).into_int_value();
    let turned = generator.builder.build_not(bit, "").expect(BUILT);
    generator.define(result, turned.into());
}

/// Generates `identical left, right`, two values of one type: whether each word, or the
/// bit of a `bool` or the bits of a `float`, is the same, so `0.0` and `-0.0` differ and
/// a NaN is itself.
pub(super) fn identical(
    generator: &mut Generator<'_>,
    result: Value,
    (left, right): (Value, Value),
) {
    let (a, b) = (generator.value(left), generator.value(right));
    let mut same = generator.types.bit.const_int(1, false);
    for (a, b) in words(generator, a).into_iter().zip(words(generator, b)) {
        let equal = generator
            .builder
            .build_int_compare(IntPredicate::EQ, a, b, "")
            .expect(BUILT);
        same = generator.builder.build_and(same, equal, "").expect(BUILT);
    }
    generator.define(result, same.into());
}

/// Returns the words of `value`: each of a pair of words, the bits of a double, or the
/// word or the bit itself.
fn words<'ctx>(generator: &Generator<'ctx>, value: BasicValueEnum<'ctx>) -> Vec<IntValue<'ctx>> {
    let builder = &generator.builder;
    match value {
        BasicValueEnum::StructValue(pair) => (0..2)
            .map(|index| {
                builder
                    .build_extract_value(pair, index, "")
                    .expect(BUILT)
                    .into_int_value()
            })
            .collect(),
        BasicValueEnum::FloatValue(double) => vec![
            builder
                .build_bit_cast(double, generator.types.word, "")
                .expect(BUILT)
                .into_int_value(),
        ],
        other => vec![other.into_int_value()],
    }
}
