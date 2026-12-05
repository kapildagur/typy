//! `str.from_int`: the runtime writes the digits.

use typy_ir::Value;

use crate::generator::Generator;
use crate::runtime::STR_FROM_INT;

/// Generates `str.from_int value`, a call of `typy_str_from_int`.
pub(super) fn from_int(generator: &mut Generator<'_>, result: Value, value: Value) {
    let text = generator
        .call(&STR_FROM_INT, &[generator.value(value)])
        .expect("typy_str_from_int returns a str");
    generator.define(result, text);
}
