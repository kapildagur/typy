//! `global.load`, `global.store` and `global.clear`: a module variable held in two LLVM
//! globals, its value and whether it is set.

use typy_ir::Value;

use crate::generator::{BUILT, Generator, Storage};
use crate::instructions::ownership::{Change, counted};

/// Generates `global.load @name`: the value, which the frame borrows.
pub(super) fn load(generator: &mut Generator<'_>, result: Value, name: &str) {
    let storage = generator.storage(name);
    let loaded = generator
        .builder
        .build_load(storage.value_type, storage.value.as_pointer_value(), "")
        .expect(BUILT);
    generator.define(result, loaded);
}

/// Generates `global.store @name, value`: the old value released when the global is
/// set, then the value moved in and the global set.
pub(super) fn store(generator: &Generator<'_>, name: &str, value: Value) {
    let storage = generator.storage(name);
    release_if_set(generator, &storage);
    let builder = &generator.builder;
    builder
        .build_store(storage.value.as_pointer_value(), generator.value(value))
        .expect(BUILT);
    builder
        .build_store(
            storage.set.as_pointer_value(),
            generator.types.flag.const_int(1, false),
        )
        .expect(BUILT);
}

/// Generates `global.clear @name`: the value released when the global is set, which is
/// then unset.
pub(super) fn clear(generator: &Generator<'_>, name: &str) {
    let storage = generator.storage(name);
    release_if_set(generator, &storage);
    generator
        .builder
        .build_store(
            storage.set.as_pointer_value(),
            generator.types.flag.const_zero(),
        )
        .expect(BUILT);
}

/// Releases the value of the global `storage` when it is set.
fn release_if_set<'ctx>(generator: &Generator<'ctx>, storage: &Storage<'ctx>) {
    let builder = &generator.builder;
    let set = builder
        .build_load(generator.types.flag, storage.set.as_pointer_value(), "")
        .expect(BUILT)
        .into_int_value();
    let old = generator.block("global.release");
    let done = generator.block("global.done");
    builder
        .build_conditional_branch(set, old, done)
        .expect(BUILT);
    builder.position_at_end(old);
    let value = builder
        .build_load(storage.value_type, storage.value.as_pointer_value(), "")
        .expect(BUILT);
    counted(generator, value, &storage.ty, Change::Release);
    builder.build_unconditional_branch(done).expect(BUILT);
    builder.position_at_end(done);
}
