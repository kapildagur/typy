//! Operations on `bool` values, each a bit: `bool.not`, the other value, which LLVM gives
//! as the bit's `xor` with true.

use typy_ir::Value;

use crate::generator::{BUILT, Generator};

/// Generates `bool.not operand`.
pub(super) fn not(generator: &mut Generator<'_>, result: Value, operand: Value) {
    let bit = generator.value(operand).into_int_value();
    let turned = generator.builder.build_not(bit, "").expect(BUILT);
    generator.define(result, turned.into());
}
