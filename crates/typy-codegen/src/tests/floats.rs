//! `float` values: doubles, their arithmetic, comparisons and division, their negation,
//! their absolute value and their text.

use typy_ir::{
    Comparison, FloatBinaryOperation, FloatUnaryOperation, FunctionBuilder, RaisingOperation,
    Successor, Terminator, Ty,
};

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

#[test]
fn float_arithmetic_and_comparisons_are_llvm_s_and_a_division_by_zero_calls_the_runtime() {
    let mut function = FunctionBuilder::new("quotient", Ty::Float);
    let left = function.parameter(Ty::Float);
    let right = function.parameter(Ty::Float);
    let sum = function.float_binary(FloatBinaryOperation::Add, left, right);
    let difference = function.float_binary(FloatBinaryOperation::Sub, sum, right);
    let product = function.float_binary(FloatBinaryOperation::Mul, difference, right);
    let comparisons = [
        Comparison::Eq,
        Comparison::Ne,
        Comparison::Lt,
        Comparison::Le,
        Comparison::Gt,
        Comparison::Ge,
    ];
    for comparison in comparisons {
        function.float_compare(comparison, product, left);
    }
    let (divided, quotient) = function.add_block(&[Ty::Float]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: RaisingOperation::FloatTruediv,
        operands: vec![product, right],
        line: 1,
        ok: Successor::new(divided, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(divided);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(quotient[0])))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.quotient");
    for part in [
        "  %2 = fadd double %0, %1\n  %3 = fsub double %2, %1\n  %4 = fmul double %3, %1\n  \
         %5 = fcmp oeq double %4, %0\n  %6 = fcmp une double %4, %0\n  \
         %7 = fcmp olt double %4, %0\n  %8 = fcmp ole double %4, %0\n  \
         %9 = fcmp ogt double %4, %0\n  %10 = fcmp oge double %4, %0\n  \
         %11 = fcmp oeq double %1, 0.000000e+00\n  \
         br i1 %11, label %float.truediv.runtime, label %float.truediv.divide\n",
        "float.truediv.divide:",
        "  %15 = fdiv double %4, %1\n  br label %b1\n",
        "float.truediv.runtime:",
        "  %16 = call i1 @typy_float_truediv(double %4, double %1, ptr %slot)\n",
        "  %12 = phi double [ %15, %float.truediv.divide ], [ %17, %float.truediv.runtime ]\n",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
}
