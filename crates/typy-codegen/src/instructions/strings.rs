//! `str.from_int`, whose digits the runtime writes, `str.from_bool`, one of two
//! constant texts, `str.repr`, which the runtime writes, and `str.concat` and the
//! comparisons of two `str` values, which the runtime makes and orders.

use inkwell::IntPredicate;
use typy_ir::{Comparison, Value};

use crate::generator::{BUILT, Generator};
use crate::instructions::constants::inline_str;
use crate::runtime::{STR_COMPARE, STR_CONCAT, STR_FROM_INT, STR_LEN, STR_REPR};

/// Generates `str.len operand`, a call of `typy_str_len`.
pub(super) fn len(generator: &mut Generator<'_>, result: Value, operand: Value) {
    let length = generator
        .call(&STR_LEN, &[generator.value(operand)])
        .expect("typy_str_len returns an int");
    generator.define(result, length);
}

/// Generates `str.repr operand`, a call of `typy_str_repr`.
pub(super) fn repr(generator: &mut Generator<'_>, result: Value, operand: Value) {
    let text = generator
        .call(&STR_REPR, &[generator.value(operand)])
        .expect("typy_str_repr returns a str");
    generator.define(result, text);
}

/// Generates `str.concat left, right`, a call of `typy_str_concat`.
pub(super) fn concat(generator: &mut Generator<'_>, result: Value, left: Value, right: Value) {
    let operands = [generator.value(left), generator.value(right)];
    let text = generator
        .call(&STR_CONCAT, &operands)
        .expect("typy_str_concat returns a str");
    generator.define(result, text);
}

/// Generates `str.COMPARISON left, right`: the order `typy_str_compare` returns, compared
/// with zero.
pub(super) fn compare(
    generator: &mut Generator<'_>,
    comparison: Comparison,
    result: Value,
    (left, right): (Value, Value),
) {
    let predicate = match comparison {
        Comparison::Eq => IntPredicate::EQ,
        Comparison::Ne => IntPredicate::NE,
        Comparison::Lt => IntPredicate::SLT,
        Comparison::Le => IntPredicate::SLE,
        Comparison::Gt => IntPredicate::SGT,
        Comparison::Ge => IntPredicate::SGE,
    };
    let operands = [generator.value(left), generator.value(right)];
    let order = generator
        .call(&STR_COMPARE, &operands)
        .expect("typy_str_compare returns an order")
        .into_int_value();
    let zero = generator.types.half.const_zero();
    let truth = generator
        .builder
        .build_int_compare(predicate, order, zero, "")
        .expect(BUILT);
    generator.define(result, truth.into());
}

/// Generates `str.from_int value`, a call of `typy_str_from_int_whole`.
pub(super) fn from_int(generator: &mut Generator<'_>, result: Value, value: Value) {
    let text = generator
        .call(&STR_FROM_INT, &[generator.value(value)])
        .expect("typy_str_from_int_whole returns a str");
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
