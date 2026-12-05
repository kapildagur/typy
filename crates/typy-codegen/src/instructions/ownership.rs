//! `release`: the end of a reference, which touches the runtime only for an object on
//! the heap.

use inkwell::IntPredicate;
use inkwell::values::{BasicValueEnum, IntValue};
use typy_ir::{Ty, Value};

use crate::generator::{BUILT, Generator};
use crate::runtime::{INT_RELEASE, STR_RELEASE, Signature};

/// Generates `release value`, of type `ty`: an `int` whose lowest bit is 1 is a big
/// integer, and a `str` whose second word's highest bit is 0 refers to a text, which the
/// runtime releases; any other value holds no reference.
pub(super) fn release(generator: &Generator<'_>, value: Value, ty: &Ty) {
    let word = generator.types.word;
    let builder = &generator.builder;
    match ty {
        Ty::Int => {
            let int = generator.value(value);
            let tag = builder
                .build_and(int.into_int_value(), word.const_int(1, false), "")
                .expect(BUILT);
            let big = builder
                .build_int_compare(IntPredicate::NE, tag, word.const_zero(), "")
                .expect(BUILT);
            when(generator, big, &INT_RELEASE, int);
        }
        Ty::Str => {
            let text = generator.value(value);
            let second = builder
                .build_extract_value(text.into_struct_value(), 1, "")
                .expect(BUILT)
                .into_int_value();
            let on_heap = builder
                .build_int_compare(IntPredicate::SGE, second, word.const_zero(), "")
                .expect(BUILT);
            when(generator, on_heap, &STR_RELEASE, text);
        }
        // `None` takes no storage, so it holds no reference.
        Ty::None => {}
    }
}

/// Calls `signature` with `value` when `condition` holds.
fn when<'ctx>(
    generator: &Generator<'ctx>,
    condition: IntValue<'ctx>,
    signature: &Signature,
    value: BasicValueEnum<'ctx>,
) {
    let call = generator.block("release.runtime");
    let done = generator.block("release.done");
    let builder = &generator.builder;
    builder
        .build_conditional_branch(condition, call, done)
        .expect(BUILT);
    builder.position_at_end(call);
    generator.call(signature, &[value]);
    builder.build_unconditional_branch(done).expect(BUILT);
    builder.position_at_end(done);
}
