//! `str.from_int`, whose digits the runtime writes, and `str.from_bool`, one of two
//! constant texts.

use typy_ir::Value;

use crate::generator::{BUILT, Generator};
use crate::instructions::constants::inline_str;
use crate::runtime::STR_FROM_INT;

/// Generates `str.from_int value`, a call of `typy_str_from_int`.
pub(super) fn from_int(generator: &mut Generator<'_>, result: Value, value: Value) {
    let text = generator
        .call(&STR_FROM_INT, &[generator.value(value)])
        .expect("typy_str_from_int returns a str");
    generator.define(result, text);
}

/// Generates `str.from_bool value`: the inline text `True` or `False`, which allocates
/// nothing.
pub(super) fn from_bool(generator: &mut Generator<'_>, result: Value, value: Value) {
    let truth = generator.value(value).into_int_value();
    let (yes, no) = (
        inline_str(generator, "True"),
        inline_str(generator, "False"),
    );
    let text = generator
        .builder
        .build_select(truth, yes, no, "")
        .expect(BUILT);
    generator.define(result, text);
}
