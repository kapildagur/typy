//! `retain` and `release`: a reference added or ended, which touches the runtime only
//! for an object on the heap.

use inkwell::IntPredicate;
use inkwell::values::{BasicValueEnum, IntValue};
use typy_ir::Ty;

use crate::generator::{BUILT, Generator};
use crate::instructions::unions;
use crate::runtime::{INT_RELEASE, INT_RETAIN, STR_RELEASE, STR_RETAIN, Signature};

/// Whether a reference is added or ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Change {
    /// `retain`.
    Retain,
    /// `release`.
    Release,
}

/// Generates `change` of `llvm`, a value of `ty`: an `int` whose lowest bit is 1 is a
/// big integer, and a `str` whose second word's highest bit is 0 refers to a text, which
/// the runtime counts; any other value holds no reference.
pub(crate) fn counted<'ctx>(
    generator: &Generator<'ctx>,
    llvm: BasicValueEnum<'ctx>,
    ty: &Ty,
    change: Change,
) {
    let word = generator.types.word;
    let builder = &generator.builder;
    let (reference, retain, release) = match ty {
        Ty::Int => {
            let tag = builder
                .build_and(llvm.into_int_value(), word.const_int(1, false), "")
                .expect(BUILT);
            let big = builder
                .build_int_compare(IntPredicate::NE, tag, word.const_zero(), "")
                .expect(BUILT);
            (big, &INT_RETAIN, &INT_RELEASE)
        }
        Ty::Str => {
            let second = builder
                .build_extract_value(llvm.into_struct_value(), 1, "")
                .expect(BUILT)
                .into_int_value();
            let on_heap = builder
                .build_int_compare(IntPredicate::SGE, second, word.const_zero(), "")
                .expect(BUILT);
            (on_heap, &STR_RETAIN, &STR_RELEASE)
        }
        Ty::Union(members) => return union(generator, llvm, members, change),
        // `None` takes no storage, a `bool` is its bit and a `float` its double, so none
        // holds a reference.
        Ty::None | Ty::Bool | Ty::Float => return,
    };
    match change {
        Change::Retain => when(generator, reference, retain, llvm, "retain"),
        Change::Release => when(generator, reference, release, llvm, "release"),
    }
}

/// Generates `change` of the union `llvm` of `members`: for each member that may hold a
/// reference, when the tag names it, `change` of the member its payload holds.
fn union<'ctx>(
    generator: &Generator<'ctx>,
    llvm: BasicValueEnum<'ctx>,
    members: &[Ty],
    change: Change,
) {
    let (tag, payload) = unions::parts(generator, llvm);
    for (index, member) in members
        .iter()
        .enumerate()
        .filter(|(_, member)| member.counted())
    {
        let builder = &generator.builder;
        let named = builder
            .build_int_compare(
                IntPredicate::EQ,
                tag,
                generator.types.word.const_int(index as u64, false),
                "",
            )
            .expect(BUILT);
        let inside = generator.block("member");
        let done = generator.block("member.done");
        builder
            .build_conditional_branch(named, inside, done)
            .expect(BUILT);
        builder.position_at_end(inside);
        let value = unions::member(generator, member, payload)
            .expect("a member that holds a reference takes storage");
        counted(generator, value, member, change);
        generator
            .builder
            .build_unconditional_branch(done)
            .expect(BUILT);
        generator.builder.position_at_end(done);
    }
}

/// Calls `signature` with `value` when `condition` holds, in blocks named after `name`.
fn when<'ctx>(
    generator: &Generator<'ctx>,
    condition: IntValue<'ctx>,
    signature: &Signature,
    value: BasicValueEnum<'ctx>,
    name: &str,
) {
    let call = generator.block(&format!("{name}.runtime"));
    let done = generator.block(&format!("{name}.done"));
    let builder = &generator.builder;
    builder
        .build_conditional_branch(condition, call, done)
        .expect(BUILT);
    builder.position_at_end(call);
    generator.call(signature, &[value]);
    builder.build_unconditional_branch(done).expect(BUILT);
    builder.position_at_end(done);
}
