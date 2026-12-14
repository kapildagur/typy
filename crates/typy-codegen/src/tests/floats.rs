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

#[test]
fn an_inline_int_converts_and_compares_inline_and_a_big_one_through_the_runtime() {
    let mut function = FunctionBuilder::new("mixed", Ty::Bool);
    let value = function.parameter(Ty::Float);
    let count = function.parameter(Ty::Int);
    let (converted, double) = function.add_block(&[Ty::Float]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: RaisingOperation::FloatFromInt,
        operands: vec![count],
        line: 1,
        ok: Successor::new(converted, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(converted);
    function.float_binary(FloatBinaryOperation::Add, value, double[0]);
    let below = function.float_int_compare(Comparison::Lt, value, count);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(below)))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.mixed");
    for part in [
        "float.from_int.inline:",
        "  %12 = ashr i64 %1, 1\n  %13 = sitofp i64 %12 to double\n",
        "  %14 = call i1 @typy_float_from_int(i64 %1, ptr %slot)\n",
        "  %4 = phi double [ %13, %float.from_int.inline ], [ %15, %float.from_int.runtime ]\n",
        "  %10 = icmp ule i64 %9, 18014398509481984\n",
        "float.lt_int.exact:",
        "  %16 = sitofp i64 %8 to double\n  %17 = fcmp olt double %0, %16\n",
        "  %18 = call i32 @typy_float_compare_int(double %0, i64 %1)\n  \
         %19 = icmp eq i32 %18, -1\n",
        "  %20 = phi i1 [ %17, %float.lt_int.exact ], [ %19, %float.lt_int.runtime ]\n",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
}

#[test]
fn each_comparison_with_an_int_tests_the_runtime_s_order_so_a_nan_holds_only_ne() {
    let mut function = FunctionBuilder::new("orders", Ty::None);
    let value = function.parameter(Ty::Float);
    let count = function.parameter(Ty::Int);
    for comparison in [
        Comparison::Eq,
        Comparison::Ne,
        Comparison::Le,
        Comparison::Gt,
        Comparison::Ge,
    ] {
        function.float_int_compare(comparison, value, count);
    }
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(None))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.orders");
    for (comparison, test) in [
        ("eq", "icmp eq i32 %"),
        ("ne", "icmp ne i32 %"),
        ("le", "icmp sle i32 %"),
        ("gt", "icmp eq i32 %"),
        ("ge", "icmp ule i32 %"),
    ] {
        let runtime = body
            .split(&format!("float.{comparison}_int.runtime:"))
            .nth(1)
            .expect("a runtime block");
        let line = runtime.lines().nth(2).expect("the test of the order");
        let against = if comparison == "gt" || comparison == "ge" {
            ", 1"
        } else {
            ", 0"
        };
        assert!(
            line.contains(test) && line.ends_with(against),
            "{comparison}: {line}"
        );
    }
}

#[test]
fn an_int_division_of_two_small_inline_words_divides_their_doubles_inline() {
    let mut function = FunctionBuilder::new("ratio", Ty::Float);
    let left = function.parameter(Ty::Int);
    let right = function.parameter(Ty::Int);
    let (divided, quotient) = function.add_block(&[Ty::Float]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: RaisingOperation::IntTruediv,
        operands: vec![left, right],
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
    let body = definition(&ir, "typy.ratio");
    for part in [
        "int.truediv.inline:",
        "sitofp i64",
        "fdiv double",
        "call i1 @typy_int_truediv(i64 %0, i64 %1, ptr %slot)",
        "icmp ne i64 %1, 0",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
}

#[test]
fn a_float_floor_division_modulo_and_power_call_the_runtime() {
    for (operation, call) in [
        (
            RaisingOperation::FloatFloordiv,
            "call i1 @typy_float_floordiv(double %0, double %1, ptr %slot)",
        ),
        (
            RaisingOperation::FloatMod,
            "call i1 @typy_float_mod(double %0, double %1, ptr %slot)",
        ),
        (
            RaisingOperation::FloatPow,
            "call i1 @typy_float_pow(double %0, double %1, ptr %slot)",
        ),
    ] {
        let mut function = FunctionBuilder::new("divided", Ty::Float);
        let left = function.parameter(Ty::Float);
        let right = function.parameter(Ty::Float);
        let (divided, result) = function.add_block(&[Ty::Float]);
        let (raised, _) = function.add_block(&[]);
        function.terminate(Terminator::Raising {
            operation,
            operands: vec![left, right],
            line: 1,
            ok: Successor::new(divided, Vec::new()),
            error: Successor::new(raised, Vec::new()),
        });
        function.switch_to(raised);
        function.terminate(Terminator::Propagate);
        function.switch_to(divided);
        let ir = ir(
            &module(vec![function.finish(Terminator::Return(Some(result[0])))]),
            Mode::Debug,
        );
        let body = definition(&ir, "typy.divided");
        assert!(body.contains(call), "{call}{body}");
    }
}

#[test]
fn float_of_a_str_calls_the_runtime_with_the_text_in_two_words() {
    let mut function = FunctionBuilder::new("parsed", Ty::Float);
    let text = function.parameter(Ty::Str);
    let (parsed, result) = function.add_block(&[Ty::Float]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: RaisingOperation::StrToFloat,
        operands: vec![text],
        line: 1,
        ok: Successor::new(parsed, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(parsed);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(result[0])))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.parsed");
    assert!(body.contains("@typy_str_to_float("), "{body}");
}

#[test]
fn int_of_a_float_calls_the_runtime() {
    let mut function = FunctionBuilder::new("whole", Ty::Int);
    let value = function.parameter(Ty::Float);
    let (whole, result) = function.add_block(&[Ty::Int]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: RaisingOperation::IntFromFloat,
        operands: vec![value],
        line: 1,
        ok: Successor::new(whole, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(whole);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(result[0])))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.whole");
    assert!(
        body.contains("call i1 @typy_int_from_float(double %0, ptr %slot)"),
        "{body}"
    );
}
