//! The code of each `int` operation: its inline path and its call of the runtime.

use typy_ir::{
    Comparison, FunctionBuilder, IntBinaryOperation, IntUnaryOperation, RaisingOperation,
    Successor, Terminator, Ty,
};

use super::{definition, ir, module};
use crate::Mode;

#[test]
fn int_add_adds_inline_words_with_overflow_checked_and_calls_the_runtime_otherwise() {
    let mut function = FunctionBuilder::new("sum", Ty::Int);
    let one = function.const_int(1_u64.into());
    let two = function.const_int(2_u64.into());
    let three = function.int_binary(IntBinaryOperation::Add, one, two);
    let six = function.int_binary(IntBinaryOperation::Add, three, three);
    let functions = module(vec![function.finish(Terminator::Return(Some(six)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.sum");
    assert!(
        body.contains(
            "int.add.done:                                     \
             ; preds = %int.add.runtime, %int.add.inline\n  \
             %4 = phi i64 [ %1, %int.add.inline ], [ %3, %int.add.runtime ]\n  \
             %5 = or i64 %4, %4\n  \
             %6 = and i64 %5, 1\n  \
             %7 = icmp eq i64 %6, 0\n  \
             br i1 %7, label %int.add.inline1, label %int.add.runtime2\n\
             \n\
             int.add.inline1:                                  ; preds = %int.add.done\n  \
             %8 = call { i64, i1 } @llvm.sadd.with.overflow.i64(i64 %4, i64 %4)\n  \
             %9 = extractvalue { i64, i1 } %8, 0\n  \
             %10 = extractvalue { i64, i1 } %8, 1\n  \
             br i1 %10, label %int.add.runtime2, label %int.add.done3\n\
             \n\
             int.add.runtime2:                                 \
             ; preds = %int.add.inline1, %int.add.done\n  \
             %11 = call i64 @typy_int_add(i64 %4, i64 %4)\n  \
             br label %int.add.done3\n\
             \n\
             int.add.done3:                                    \
             ; preds = %int.add.runtime2, %int.add.inline1\n  \
             %12 = phi i64 [ %9, %int.add.inline1 ], [ %11, %int.add.runtime2 ]\n  \
             %13 = insertvalue { i64, i1 } poison, i64 %12, 0\n  \
             %14 = insertvalue { i64, i1 } %13, i1 false, 1\n  \
             ret { i64, i1 } %14\n"
        ),
        "{body}"
    );
    assert!(ir.contains("declare i64 @typy_int_add(i64, i64)\n"));
}

#[test]
fn int_sub_subtracts_inline_words_with_overflow_checked_and_calls_the_runtime_otherwise() {
    let mut function = FunctionBuilder::new("difference", Ty::Int);
    let seven = function.const_int(7_u64.into());
    let three = function.const_int(3_u64.into());
    let four = function.int_binary(IntBinaryOperation::Sub, seven, three);
    let functions = module(vec![function.finish(Terminator::Return(Some(four)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.difference");
    // The words of constants are known, so the builder folds the test of their tags.
    for line in [
        "br i1 true, label %int.sub.inline, label %int.sub.runtime\n",
        "%0 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 14, i64 6)\n",
        "br i1 %2, label %int.sub.runtime, label %int.sub.done\n",
        "%3 = call i64 @typy_int_sub(i64 14, i64 6)\n",
        "%4 = phi i64 [ %1, %int.sub.inline ], [ %3, %int.sub.runtime ]\n",
    ] {
        assert!(body.contains(line), "{line}{body}");
    }
    assert!(ir.contains("declare i64 @typy_int_sub(i64, i64)\n"));
}

#[test]
fn int_mul_multiplies_a_word_by_the_other_value_and_calls_the_runtime_otherwise() {
    let mut function = FunctionBuilder::new("product", Ty::Int);
    let seven = function.const_int(7_u64.into());
    let three = function.const_int(3_u64.into());
    let product = function.int_binary(IntBinaryOperation::Mul, seven, three);
    let functions = module(vec![function.finish(Terminator::Return(Some(product)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.product");
    // The word of 3 shifted right by one is 3 itself, which the builder folds.
    for line in [
        "%0 = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 14, i64 3)\n",
        "%3 = call i64 @typy_int_mul(i64 14, i64 6)\n",
    ] {
        assert!(body.contains(line), "{line}{body}");
    }
    assert!(ir.contains("declare i64 @typy_int_mul(i64, i64)\n"));
}

#[test]
fn a_bitwise_operation_on_inline_words_never_overflows_and_calls_the_runtime_otherwise() {
    for (operation, instruction, runtime) in [
        (IntBinaryOperation::And, "and", "typy_int_and"),
        (IntBinaryOperation::Or, "or", "typy_int_or"),
        (IntBinaryOperation::Xor, "xor", "typy_int_xor"),
    ] {
        let mut function = FunctionBuilder::new("bits", Ty::Int);
        let left = function.parameter(Ty::Int);
        let right = function.parameter(Ty::Int);
        let result = function.int_binary(operation, left, right);
        let functions = module(vec![function.finish(Terminator::Return(Some(result)))]);
        let ir = ir(&functions, Mode::Debug);
        let body = definition(&ir, "typy.bits");
        let name = operation.name();
        for line in [
            format!("%5 = {instruction} i64 %0, %1\n"),
            format!("br i1 false, label %int.{name}.runtime, label %int.{name}.done\n"),
            format!("%6 = call i64 @{runtime}(i64 %0, i64 %1)\n"),
        ] {
            assert!(body.contains(&line), "{line}{body}");
        }
    }
}

#[test]
fn a_unary_operation_tests_one_tag_and_calls_the_runtime_for_a_big_operand_or_an_overflow() {
    for (operation, inline, runtime) in [
        (
            IntUnaryOperation::Neg,
            "%3 = call { i64, i1 } @llvm.ssub.with.overflow.i64(i64 0, i64 %0)\n",
            "typy_int_neg",
        ),
        (
            IntUnaryOperation::Invert,
            "%3 = xor i64 %0, -2\n",
            "typy_int_invert",
        ),
        (
            IntUnaryOperation::Abs,
            "%3 = call i64 @llvm.abs.i64(i64 %0, i1 false)\n  %4 = icmp slt i64 %3, 0\n",
            "typy_int_abs",
        ),
    ] {
        let mut function = FunctionBuilder::new("unary", Ty::Int);
        let operand = function.parameter(Ty::Int);
        let result = function.int_unary(operation, operand);
        let functions = module(vec![function.finish(Terminator::Return(Some(result)))]);
        let ir = ir(&functions, Mode::Debug);
        let body = definition(&ir, "typy.unary");
        let name = operation.name();
        for line in [
            "%1 = and i64 %0, 1\n".to_owned(),
            format!("br i1 %2, label %int.{name}.inline, label %int.{name}.runtime\n"),
            inline.to_owned(),
            format!("call i64 @{runtime}(i64 %0)\n"),
        ] {
            assert!(body.contains(&line), "{line}{body}");
        }
        assert!(ir.contains(&format!("declare i64 @{runtime}(i64)\n")));
    }
}

#[test]
fn a_comparison_compares_inline_words_and_the_runtime_s_order_otherwise() {
    let mut function = FunctionBuilder::new("less", Ty::Bool);
    let left = function.parameter(Ty::Int);
    let right = function.parameter(Ty::Int);
    let result = function.int_compare(Comparison::Lt, left, right);
    let functions = module(vec![function.finish(Terminator::Return(Some(result)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.less");
    assert!(
        body.contains(
            "entry:\n  \
             %2 = or i64 %0, %1\n  \
             %3 = and i64 %2, 1\n  \
             %4 = icmp eq i64 %3, 0\n  \
             br i1 %4, label %int.lt.inline, label %int.lt.runtime\n\
             \n\
             int.lt.inline:                                    ; preds = %entry\n  \
             %5 = icmp slt i64 %0, %1\n  \
             br label %int.lt.done\n\
             \n\
             int.lt.runtime:                                   ; preds = %entry\n  \
             %6 = call i32 @typy_int_compare(i64 %0, i64 %1)\n  \
             %7 = icmp slt i32 %6, 0\n  \
             br label %int.lt.done\n\
             \n\
             int.lt.done:                                      \
             ; preds = %int.lt.runtime, %int.lt.inline\n  \
             %8 = phi i1 [ %5, %int.lt.inline ], [ %7, %int.lt.runtime ]\n  \
             %9 = insertvalue { i1, i1 } poison, i1 %8, 0\n  \
             %10 = insertvalue { i1, i1 } %9, i1 false, 1\n  \
             ret { i1, i1 } %10\n"
        ),
        "{body}"
    );
    assert!(ir.contains("declare i32 @typy_int_compare(i64, i64)\n"));
}

#[test]
fn each_comparison_compares_the_words_and_the_order_with_its_signed_predicate() {
    for (comparison, predicate) in [
        (Comparison::Eq, "eq"),
        (Comparison::Ne, "ne"),
        (Comparison::Lt, "slt"),
        (Comparison::Le, "sle"),
        (Comparison::Gt, "sgt"),
        (Comparison::Ge, "sge"),
    ] {
        let mut function = FunctionBuilder::new("compare", Ty::Bool);
        let left = function.parameter(Ty::Int);
        let right = function.parameter(Ty::Int);
        let result = function.int_compare(comparison, left, right);
        let functions = module(vec![function.finish(Terminator::Return(Some(result)))]);
        let ir = ir(&functions, Mode::Debug);
        let body = definition(&ir, "typy.compare");
        for line in [
            format!("%5 = icmp {predicate} i64 %0, %1\n"),
            format!("%7 = icmp {predicate} i32 %6, 0\n"),
        ] {
            assert!(body.contains(&line), "{line}{body}");
        }
    }
}

#[test]
fn min_and_max_pick_an_inline_word_and_call_the_runtime_otherwise() {
    for (operation, intrinsic, runtime) in [
        (IntBinaryOperation::Min, "smin", "typy_int_min"),
        (IntBinaryOperation::Max, "smax", "typy_int_max"),
    ] {
        let mut function = FunctionBuilder::new("pick", Ty::Int);
        let left = function.parameter(Ty::Int);
        let right = function.parameter(Ty::Int);
        let result = function.int_binary(operation, left, right);
        let functions = module(vec![function.finish(Terminator::Return(Some(result)))]);
        let ir = ir(&functions, Mode::Debug);
        let body = definition(&ir, "typy.pick");
        let name = operation.name();
        for line in [
            format!("%5 = call i64 @llvm.{intrinsic}.i64(i64 %0, i64 %1)\n"),
            format!("br i1 false, label %int.{name}.runtime, label %int.{name}.done\n"),
            format!("%6 = call i64 @{runtime}(i64 %0, i64 %1)\n"),
        ] {
            assert!(body.contains(&line), "{line}{body}");
        }
    }
}

#[test]
fn a_power_always_calls_the_runtime() {
    let mut function = FunctionBuilder::new("power", Ty::Int);
    let left = function.parameter(Ty::Int);
    let right = function.parameter(Ty::Int);
    let result = function.int_binary(IntBinaryOperation::Pow, left, right);
    let functions = module(vec![function.finish(Terminator::Return(Some(result)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.power");
    assert!(
        body.contains("call i64 @typy_int_pow(i64 %0, i64 %1)"),
        "{body}"
    );
}

#[test]
fn a_bool_is_the_inline_word_of_0_or_1() {
    let mut function = FunctionBuilder::new("number", Ty::Int);
    let truth = function.parameter(Ty::Bool);
    let number = function.int_from_bool(truth);
    let functions = module(vec![function.finish(Terminator::Return(Some(number)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.number");
    assert!(
        body.contains("%1 = zext i1 %0 to i64\n  %2 = shl i64 %1, 1\n"),
        "{body}"
    );
}

#[test]
fn the_truth_of_an_int_is_whether_its_word_is_not_zero() {
    let mut function = FunctionBuilder::new("truth", Ty::Bool);
    let number = function.parameter(Ty::Int);
    let truth = function.int_truth(number);
    let functions = module(vec![function.finish(Terminator::Return(Some(truth)))]);
    let ir = ir(&functions, Mode::Debug);
    let body = definition(&ir, "typy.truth");
    assert!(
        body.contains("  %1 = icmp ne i64 %0, 0\n  %2 = insertvalue { i1, i1 } poison, i1 %1, 0\n  %3 = insertvalue { i1, i1 } %2, i1 false, 1\n  ret { i1, i1 } %3\n"),
        "{body}"
    );
}

/// Returns the function `name` of `(left, right)` that ends its entry with
/// `int.OPERATION left, right`, or of `left` alone, by `left + 1`, when `added`, and
/// returns the result or propagates.
fn raising(name: &str, operation: RaisingOperation, added: bool) -> typy_ir::Function {
    let mut function = FunctionBuilder::new(name, Ty::Int);
    let left = function.parameter(Ty::Int);
    let right = if added {
        let one = function.const_int(1_u64.into());
        function.int_binary(IntBinaryOperation::Add, left, one)
    } else {
        function.parameter(Ty::Int)
    };
    let (shifted, results) = function.add_block(&[Ty::Int]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation,
        operands: vec![left, right],
        line: 4,
        ok: Successor::new(shifted, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(shifted);
    function.finish(Terminator::Return(Some(results[0])))
}

#[test]
fn a_raising_operation_calls_the_runtime_with_a_slot_of_the_frame_for_its_result() {
    let functions = module(vec![
        raising("shift", RaisingOperation::IntLshift, false),
        raising("halve", RaisingOperation::IntRshift, true),
        raising("quotient", RaisingOperation::IntFloordiv, false),
        raising("remainder", RaisingOperation::IntMod, false),
    ]);
    let ir = ir(&functions, Mode::Debug);
    let shift = definition(&ir, "typy.shift");
    for part in [
        "entry:\n  %slot = alloca i64, align 8\n  \
         %2 = call i1 @typy_int_lshift(i64 %0, i64 %1, ptr %slot)\n  \
         %3 = load i64, ptr %slot, align 8\n  \
         br i1 %2, label %raised, label %b1\n",
        "b1:                                               ; preds = %entry\n  \
         %4 = phi i64 [ %3, %entry ]\n",
        "raised:                                           ; preds = %entry\n  \
         call void @typy_traceback_add(ptr @typy.site.",
    ] {
        assert!(shift.contains(part), "{part}{shift}");
    }
    let halve = definition(&ir, "typy.halve");
    for part in [
        "entry:\n  %slot = alloca i64, align 8\n  %1 = or i64 %0, 2\n",
        "call i1 @typy_int_rshift(i64 %0, i64 %",
    ] {
        assert!(halve.contains(part), "{part}{halve}");
    }
    for declaration in [
        "declare i1 @typy_int_lshift(i64, i64, ptr)\n",
        "declare i1 @typy_int_rshift(i64, i64, ptr)\n",
        "declare i1 @typy_int_floordiv(i64, i64, ptr)\n",
        "declare i1 @typy_int_mod(i64, i64, ptr)\n",
    ] {
        assert!(ir.contains(declaration), "{declaration}{ir}");
    }
}

#[test]
fn floor_division_and_modulo_divide_two_inline_words_and_call_the_runtime_otherwise() {
    let functions = module(vec![
        raising("quotient", RaisingOperation::IntFloordiv, false),
        raising("remainder", RaisingOperation::IntMod, false),
    ]);
    let ir = ir(&functions, Mode::Debug);
    let quotient = definition(&ir, "typy.quotient");
    for part in [
        "  br i1 %4, label %int.floordiv.inline, label %int.floordiv.runtime\n",
        "  %5 = phi i64 [ %20, %int.floordiv.divide ], [ %10, %int.floordiv.runtime ]\n",
        "int.floordiv.inline:                              ; preds = %entry\n  \
         %8 = icmp eq i64 %1, 0\n  \
         br i1 %8, label %int.floordiv.runtime, label %int.floordiv.divide\n",
        "  %9 = call i1 @typy_int_floordiv(i64 %0, i64 %1, ptr %slot)\n",
        "  %11 = sdiv i64 %0, %1\n  %12 = srem i64 %0, %1\n",
        "@llvm.sadd.with.overflow.i64(i64 %18, i64 %18)",
        "  br i1 %21, label %int.floordiv.runtime, label %b1\n",
    ] {
        assert!(quotient.contains(part), "{part}{quotient}");
    }
    let remainder = definition(&ir, "typy.remainder");
    for part in [
        "  %5 = phi i64 [ %18, %int.mod.divide ], [ %10, %int.mod.runtime ]\n",
        "  %9 = call i1 @typy_int_mod(i64 %0, i64 %1, ptr %slot)\n",
        "  %17 = add i64 %12, %1\n  %18 = select i1 %16, i64 %17, i64 %12\n  \
         br i1 false, label %int.mod.runtime, label %b1\n",
    ] {
        assert!(remainder.contains(part), "{part}{remainder}");
    }
}
