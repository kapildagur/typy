//! `float` values: constants, their negation and absolute value, and their text.

use crate::builder::FunctionBuilder;
use crate::instructions::Terminator;
use crate::module::Module;
use crate::operations::FloatUnaryOperation;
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
