//! Unions (ADR-0015): two words, the tag, the index of the member a value is, and the
//! payload, which holds the member: an `int`'s word as it is, a `float`'s bits, a
//! `bool` widened to a word, and 0 for `None`. `union.wrap` makes one, and `match` goes
//! to the arm of its tag with the member taken back out.

use inkwell::values::{BasicValue, BasicValueEnum, IntValue};
use typy_ir::{Function, Successor, Ty, Value};

use crate::generator::{BUILT, Generator};
use crate::instructions::flow::Flow;

/// Generates `result = union.wrap value into ty`, of `function`.
pub(super) fn wrap(
    generator: &mut Generator<'_>,
    function: &Function,
    (result, value): (Value, Value),
    ty: &Ty,
) {
    let member = function.ty(value);
    let index = ty
        .members()
        .iter()
        .position(|candidate| candidate == member)
        .expect("the verifier wraps a member of the union");
    let payload = payload(generator, member, value);
    let tag = generator.types.word.const_int(index as u64, false);
    let union = generator.types.union.get_undef();
    let builder = &generator.builder;
    let union = builder.build_insert_value(union, tag, 0, "").expect(BUILT);
    let union = builder
        .build_insert_value(union, payload, 1, "")
        .expect(BUILT)
        .into_struct_value();
    generator.define(result, union.as_basic_value_enum());
}

/// Returns the payload word of `value`, a member of type `member`: an `Int`, a `Float`
/// or a `Bool`, as no value is `None` and the verifier refuses a wider member.
fn payload<'ctx>(generator: &Generator<'ctx>, member: &Ty, value: Value) -> IntValue<'ctx> {
    let word = generator.types.word;
    let builder = &generator.builder;
    let llvm = generator.value(value);
    match member {
        Ty::Int => llvm.into_int_value(),
        Ty::Float => builder
            .build_bit_cast(llvm, word, "")
            .expect(BUILT)
            .into_int_value(),
        _ => builder
            .build_int_z_extend(llvm.into_int_value(), word, "")
            .expect(BUILT),
    }
}

/// Returns the tag and the payload of the union `value`.
pub(crate) fn parts<'ctx>(
    generator: &Generator<'ctx>,
    value: BasicValueEnum<'ctx>,
) -> (IntValue<'ctx>, IntValue<'ctx>) {
    let union = value.into_struct_value();
    let field = |index| {
        generator
            .builder
            .build_extract_value(union, index, "")
            .expect(BUILT)
            .into_int_value()
    };
    (field(0), field(1))
}

/// Returns the member of type `member` the payload word `payload` holds, or none for
/// `None`, which takes no storage.
pub(crate) fn member<'ctx>(
    generator: &Generator<'ctx>,
    member: &Ty,
    payload: IntValue<'ctx>,
) -> Option<BasicValueEnum<'ctx>> {
    let builder = &generator.builder;
    match member {
        Ty::Int => Some(payload.as_basic_value_enum()),
        Ty::Float => Some(
            builder
                .build_bit_cast(payload, generator.types.double, "")
                .expect(BUILT),
        ),
        Ty::Bool => Some(
            builder
                .build_int_truncate(payload, generator.types.bit, "")
                .expect(BUILT)
                .as_basic_value_enum(),
        ),
        _ => None,
    }
}

/// Generates `match value, arms`, of `function`: each member taken out of the payload,
/// then a switch on the tag to the arm of each, the last arm the switch's default.
pub(super) fn r#match<'ctx>(
    generator: &Generator<'ctx>,
    flow: &Flow<'ctx>,
    function: &Function,
    value: Value,
    arms: &[Successor],
) {
    let (tag, payload) = parts(generator, generator.value(value));
    let mut targets = Vec::new();
    let members = function.ty(value).members();
    for (index, (ty, arm)) in members.iter().zip(arms).enumerate() {
        let given: Vec<BasicValueEnum<'ctx>> = member(generator, ty, payload).into_iter().collect();
        let block = flow.enter_given(generator, arm, &given);
        targets.push((generator.types.word.const_int(index as u64, false), block));
    }
    let (_, default) = targets.pop().expect("a union has members");
    generator
        .builder
        .build_switch(tag, default, &targets)
        .expect(BUILT);
}
