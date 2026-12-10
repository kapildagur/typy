//! `float` values: doubles, their negation, their absolute value and their text.

use typy_ir::{FloatUnaryOperation, FunctionBuilder, Terminator, Ty};

use super::{definition, ir, module};
use crate::Mode;

#[test]
fn a_float_is_a_double_whose_text_the_runtime_writes() {
    let mut function = FunctionBuilder::new("shown", Ty::Str);
    let value = function.parameter(Ty::Float);
    let negated = function.float_unary(FloatUnaryOperation::Neg, value);
    let absolute = function.float_unary(FloatUnaryOperation::Abs, negated);
    function.release(absolute);
    let text = function.str_from_float(absolute);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(text)))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.shown");
    for part in [
        "@typy.shown(double %0)",
        "  %1 = fneg double %0\n  %2 = call double @llvm.fabs.f64(double %1)\n  \
         %3 = call { i64, i64 } @typy_str_from_float(double %2)\n",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
}

#[test]
fn a_function_returns_a_float_with_the_bit_that_tells_whether_it_raised() {
    let mut function = FunctionBuilder::new("half", Ty::Float);
    let half = function.const_float(0.5);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(half)))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.half");
    for part in [
        "{ double, i1 } @typy.half()",
        "  ret { double, i1 } { double 5.000000e-01, i1 false }\n",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
}
