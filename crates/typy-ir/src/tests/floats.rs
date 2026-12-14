//! `float` values: constants, their arithmetic, comparisons and division, their negation
//! and absolute value, and their text.

use crate::builder::FunctionBuilder;
use crate::instructions::{Successor, Terminator};
use crate::module::Module;
use crate::operations::{Comparison, FloatBinaryOperation, FloatUnaryOperation, RaisingOperation};
use crate::types::Ty;
use crate::verify::verify;

#[test]
fn a_float_is_a_constant_its_negation_its_absolute_value_and_its_text() {
    let mut builder = FunctionBuilder::new("f", Ty::Str);
    let half = builder.const_float(0.5);
    let negated = builder.float_unary(FloatUnaryOperation::Neg, half);
    let absolute = builder.float_unary(FloatUnaryOperation::Abs, negated);
    let text = builder.str_from_float(absolute);
    let number = builder.const_int(1.into());
    builder.float_unary(FloatUnaryOperation::Neg, number);
    builder.str_from_float(number);
    for value in [f64::INFINITY, f64::NAN, -0.0, 1e16] {
        builder.const_float(value);
    }
    builder.retain(half);
    builder.release(text);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(text))));
    assert!(
        module.text().contains(
            "  %0 = const.float 0.5\n  %1 = float.neg %0\n  %2 = float.abs %1\n  \
             %3 = str.from_float %2\n"
        ),
        "{}",
        module.text()
    );
    assert!(
        module.text().contains(
            "  %7 = const.float inf\n  %8 = const.float NaN\n  %9 = const.float -0.0\n  \
             %10 = const.float 1e16\n"
        ),
        "{}",
        module.text()
    );
    assert_eq!(
        verify(&module),
        [
            "function @f, block b0, instruction 5: float.neg takes Float for %4, and %4 is Int",
            "function @f, block b0, instruction 6: str.from_float takes Float for %4, and %4 is Int",
            "function @f, block b0, instruction 11: retain takes a type that may hold a reference, \
             and %0 is Float",
        ]
    );
}

#[test]
fn a_function_takes_and_returns_a_float() {
    let mut builder = FunctionBuilder::new("negate", Ty::Float);
    let value = builder.parameter(Ty::Float);
    let negated = builder.float_unary(FloatUnaryOperation::Neg, value);
    assert_eq!(builder.ty(negated), &Ty::Float);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(negated))));
    assert_eq!(verify(&module), Vec::<String>::new());
    assert!(
        module
            .text()
            .starts_with("function @negate(%0: Float) -> Float {\nb0:\n  %1 = float.neg %0\n"),
        "{}",
        module.text()
    );
}

#[test]
fn float_arithmetic_and_comparisons_take_floats_and_division_may_raise() {
    let mut builder = FunctionBuilder::new("f", Ty::Float);
    let half = builder.const_float(0.5);
    let sum = builder.float_binary(FloatBinaryOperation::Add, half, half);
    let difference = builder.float_binary(FloatBinaryOperation::Sub, sum, half);
    let product = builder.float_binary(FloatBinaryOperation::Mul, difference, half);
    builder.float_compare(Comparison::Lt, product, half);
    let number = builder.const_int(1.into());
    builder.float_binary(FloatBinaryOperation::Add, number, half);
    builder.float_compare(Comparison::Ne, half, number);
    let (divided, quotient) = builder.add_block(&[Ty::Float]);
    let (raised, _) = builder.add_block(&[]);
    builder.terminate(Terminator::Raising {
        operation: RaisingOperation::FloatTruediv,
        operands: vec![product, half],
        line: 4,
        ok: Successor::new(divided, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    builder.switch_to(raised);
    builder.terminate(Terminator::Propagate);
    builder.switch_to(divided);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(quotient[0]))));
    for part in [
        "  %1 = float.add %0, %0\n  %2 = float.sub %1, %0\n  %3 = float.mul %2, %0\n  \
         %4 = float.lt %3, %0\n",
        "  float.truediv %3, %0 line 4, ok b1(), error b2()\nb1(%8: Float):\n",
    ] {
        assert!(module.text().contains(part), "{part}{}", module.text());
    }
    assert_eq!(
        verify(&module),
        [
            "function @f, block b0, instruction 6: float.add takes Float for %5, and %5 is Int",
            "function @f, block b0, instruction 7: float.ne takes Float for %5, and %5 is Int",
        ]
    );
}

#[test]
fn a_float_compares_with_an_int_and_converts_from_one_which_may_raise() {
    let mut builder = FunctionBuilder::new("f", Ty::Float);
    let half = builder.const_float(0.5);
    let one = builder.const_int(1.into());
    builder.float_int_compare(Comparison::Le, half, one);
    builder.float_int_compare(Comparison::Le, one, half);
    let (converted, value) = builder.add_block(&[Ty::Float]);
    let (raised, _) = builder.add_block(&[]);
    builder.terminate(Terminator::Raising {
        operation: RaisingOperation::FloatFromInt,
        operands: vec![one],
        line: 2,
        ok: Successor::new(converted, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    builder.switch_to(raised);
    builder.terminate(Terminator::Propagate);
    builder.switch_to(converted);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(value[0]))));
    for part in [
        "  %2 = float.le_int %0, %1\n",
        "  float.from_int %1 line 2, ok b1(), error b2()\nb1(%4: Float):\n",
    ] {
        assert!(module.text().contains(part), "{part}{}", module.text());
    }
    assert_eq!(
        verify(&module),
        [
            "function @f, block b0, instruction 3: float.le_int takes Float for %1, and %1 is Int",
            "function @f, block b0, instruction 3: float.le_int takes Int for %0, and %0 is Float",
        ]
    );
}

#[test]
fn int_truediv_takes_two_ints_and_gives_a_float() {
    let operation = RaisingOperation::IntTruediv;
    assert_eq!(operation.name(), "int.truediv");
    assert_eq!(operation.operands(), [Ty::Int, Ty::Int]);
    assert_eq!(operation.result(), Ty::Float);
}

#[test]
fn float_floordiv_mod_and_pow_take_two_floats_and_give_a_float() {
    for (operation, name) in [
        (RaisingOperation::FloatFloordiv, "float.floordiv"),
        (RaisingOperation::FloatMod, "float.mod"),
        (RaisingOperation::FloatPow, "float.pow"),
    ] {
        assert_eq!(operation.name(), name);
        assert_eq!(operation.operands(), [Ty::Float, Ty::Float]);
        assert_eq!(operation.result(), Ty::Float);
    }
}

#[test]
fn int_from_float_takes_a_float_and_gives_an_int() {
    let operation = RaisingOperation::IntFromFloat;
    assert_eq!(operation.name(), "int.from_float");
    assert_eq!(operation.operands(), [Ty::Float]);
    assert_eq!(operation.result(), Ty::Int);
}
