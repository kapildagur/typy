//! The code of `str` values: constants inline or compiled into the program, the text of
//! an `int`, the release of a text, and the joining and the order of two, which the
//! runtime takes.

use typy_ir::{FunctionBuilder, Terminator, Ty};

use super::{definition, ir, module, print_sum};
use crate::Mode;

#[test]
fn a_str_of_15_bytes_or_fewer_is_held_in_its_two_words_with_its_flags_and_length() {
    for (text, words) in [
        ("", "i64 0, i64 -4611686018427387904"),
        ("\n", "i64 10, i64 -4539628424389459968"),
        (
            "abcdefghijklmno",
            "i64 7523094288207667809, i64 -3499456969194116503",
        ),
        ("\u{e9}", "i64 43459, i64 -9079256848778919936"),
    ] {
        let mut function = FunctionBuilder::new("text", Ty::Str);
        let constant = function.const_str(text);
        let functions = module(vec![function.finish(Terminator::Return(Some(constant)))]);
        let ir = ir(&functions, Mode::Debug);
        assert!(
            definition(&ir, "typy.text").contains(&format!(
                "  ret {{ {{ i64, i64 }}, i1 }} {{ {{ i64, i64 }} {{ {words} }}, i1 false }}\n"
            )),
            "{text:?}"
        );
        assert!(!ir.contains("@typy.object"));
    }
}

#[test]
fn a_longer_str_is_the_address_of_an_immortal_text_and_its_length() {
    for (text, object, length) in [
        (
            "abcdefghijklmnop",
            "{ i32, i32, i64, i64, i64, [16 x i8] } { i32 -1, i32 2, i64 16, i64 16, \
             i64 1, [16 x i8] c\"abcdefghijklmnop\" }, align 64",
            16,
        ),
        (
            "caf\u{e9} au lait, s'il vous pla\u{ee}t",
            "{ i32, i32, i64, i64, i64, [31 x i8] } { i32 -1, i32 2, i64 31, i64 29, \
             i64 0, [31 x i8] c\"caf\\C3\\A9 au lait, s'il vous pla\\C3\\AEt\" }, align 64",
            31,
        ),
    ] {
        let mut function = FunctionBuilder::new("text", Ty::Str);
        let constant = function.const_str(text);
        let functions = module(vec![function.finish(Terminator::Return(Some(constant)))]);
        let ir = ir(&functions, Mode::Debug);
        assert!(
            ir.contains(&format!(
                "@typy.object.0 = private unnamed_addr constant {object}\n"
            )),
            "{text}"
        );
        assert!(definition(&ir, "typy.text").contains(&format!(
            "  ret {{ {{ i64, i64 }}, i1 }} \
             {{ {{ i64, i64 }} {{ i64 ptrtoint (ptr @typy.object.0 to i64), i64 {length} }}, \
             i1 false }}\n"
        )));
    }
}

#[test]
fn str_from_int_calls_the_runtime_with_a_slot_and_a_str_goes_to_it_as_its_two_words() {
    let ir = ir(&print_sum(), Mode::Debug);
    let body = definition(&ir, "typy.__main__");
    for part in [
        "  %8 = call i1 @typy_str_from_int(i64 %7, ptr %slot)\n  \
         %9 = load { i64, i64 }, ptr %slot, align 8\n  \
         br i1 %8, label %raised, label %b1\n",
        "  %10 = extractvalue { i64, i64 } %0, 0\n  \
         %11 = extractvalue { i64, i64 } %0, 1\n  \
         call void @typy_write_stdout(i64 %10, i64 %11)\n",
        "  call void @typy_write_stdout(i64 10, i64 -4539628424389459968)\n",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
}

#[test]
#[allow(
    deprecated,
    reason = "the deprecated instruction keeps working until 0.6"
)]
fn the_deprecated_str_from_int_calls_the_runtime_for_every_digit() {
    let mut function = FunctionBuilder::new("whole", Ty::Str);
    let number = function.parameter(Ty::Int);
    let text = function.str_from_int(number);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(text)))]),
        Mode::Debug,
    );
    assert!(
        definition(&ir, "typy.whole")
            .contains("  %1 = call { i64, i64 } @typy_str_from_int_whole(i64 %0)\n"),
        "{ir}"
    );
}

#[test]
fn release_of_a_str_calls_the_runtime_only_when_its_second_word_is_not_negative() {
    let ir = ir(&print_sum(), Mode::Debug);
    assert!(definition(&ir, "typy.__main__").contains(
        "  %12 = extractvalue { i64, i64 } %0, 1\n  \
         %13 = icmp sge i64 %12, 0\n  \
         br i1 %13, label %release.runtime1, label %release.done2\n\
         \n\
         release.runtime1:                                 ; preds = %release.done\n  \
         %14 = extractvalue { i64, i64 } %0, 0\n  \
         %15 = extractvalue { i64, i64 } %0, 1\n  \
         call void @typy_str_release(i64 %14, i64 %15)\n"
    ));
}

#[test]
fn str_values_join_and_compare_through_the_runtime() {
    let mut function = FunctionBuilder::new("joined", Ty::Bool);
    let left = function.parameter(Ty::Str);
    let right = function.parameter(Ty::Str);
    let joined = function.str_concat(left, right);
    let mut results = Vec::new();
    for comparison in [
        typy_ir::Comparison::Eq,
        typy_ir::Comparison::Ne,
        typy_ir::Comparison::Lt,
        typy_ir::Comparison::Le,
        typy_ir::Comparison::Gt,
        typy_ir::Comparison::Ge,
    ] {
        results.push(function.str_compare(comparison, joined, right));
    }
    function.release(joined);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(results[2])))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.joined");
    for part in [
        "call { i64, i64 } @typy_str_concat(i64 %2, i64 %3, i64 %4, i64 %5)",
        "@typy_str_compare(i64 ",
        "icmp eq i32 ",
        "icmp ne i32 ",
        "icmp slt i32 ",
        "icmp sle i32 ",
        "icmp sgt i32 ",
        "icmp sge i32 ",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
    for declaration in [
        "declare { i64, i64 } @typy_str_concat(i64, i64, i64, i64)\n",
        "declare i32 @typy_str_compare(i64, i64, i64, i64)\n",
    ] {
        assert!(ir.contains(declaration), "{declaration}{ir}");
    }
}

#[test]
fn a_repetition_passes_the_text_s_words_and_the_count_and_a_slot_for_the_str() {
    let mut function = FunctionBuilder::new("repeated", Ty::Str);
    let text = function.parameter(Ty::Str);
    let count = function.parameter(Ty::Int);
    let (done, results) = function.add_block(&[Ty::Str]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: typy_ir::RaisingOperation::StrRepeat,
        operands: vec![text, count],
        line: 3,
        ok: typy_ir::Successor::new(done, Vec::new()),
        error: typy_ir::Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(done);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(results[0])))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.repeated");
    for part in [
        "entry:\n  %slot = alloca { i64, i64 }, align 8\n",
        "  %4 = call i1 @typy_str_repeat(i64 %2, i64 %3, i64 %1, ptr %slot)\n  \
         %5 = load { i64, i64 }, ptr %slot, align 8\n",
    ] {
        assert!(body.contains(part), "{part}{body}");
    }
    assert!(
        ir.contains("declare i1 @typy_str_repeat(i64, i64, i64, ptr)\n"),
        "{ir}"
    );
}

#[test]
fn the_length_of_a_str_is_the_runtime_s_count_of_its_code_points() {
    let mut function = FunctionBuilder::new("length", Ty::Int);
    let text = function.parameter(Ty::Str);
    let length = function.str_len(text);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(length)))]),
        Mode::Debug,
    );
    assert!(
        definition(&ir, "typy.length").contains("  %3 = call i64 @typy_str_len(i64 %1, i64 %2)\n"),
        "{ir}"
    );
}

#[test]
fn the_repr_of_a_str_is_the_runtime_s() {
    let mut function = FunctionBuilder::new("quoted", Ty::Str);
    let text = function.parameter(Ty::Str);
    let quoted = function.str_repr(text);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(quoted)))]),
        Mode::Debug,
    );
    assert!(
        definition(&ir, "typy.quoted")
            .contains("  %3 = call { i64, i64 } @typy_str_repr(i64 %1, i64 %2)\n"),
        "{ir}"
    );
}

#[test]
fn an_index_of_a_str_is_the_runtime_s_getitem() {
    let mut function = FunctionBuilder::new("item", Ty::Str);
    let text = function.parameter(Ty::Str);
    let index = function.parameter(Ty::Int);
    let (done, results) = function.add_block(&[Ty::Str]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: typy_ir::RaisingOperation::StrGetitem,
        operands: vec![text, index],
        line: 1,
        ok: typy_ir::Successor::new(done, Vec::new()),
        error: typy_ir::Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(done);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(Some(results[0])))]),
        Mode::Debug,
    );
    assert!(
        ir.contains("declare i1 @typy_str_getitem(i64, i64, i64, ptr)\n"),
        "{ir}"
    );
}

#[test]
fn a_write_that_may_raise_takes_no_slot_as_it_gives_no_value() {
    let mut function = FunctionBuilder::new("show", Ty::None);
    let text = function.parameter(Ty::Str);
    let (done, _) = function.add_block(&[]);
    let (raised, _) = function.add_block(&[]);
    function.terminate(Terminator::Raising {
        operation: typy_ir::RaisingOperation::StrWrite,
        operands: vec![text],
        line: 1,
        ok: typy_ir::Successor::new(done, Vec::new()),
        error: typy_ir::Successor::new(raised, Vec::new()),
    });
    function.switch_to(raised);
    function.terminate(Terminator::Propagate);
    function.switch_to(done);
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(None))]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.show");
    assert!(
        body.contains(
            "  %3 = call i1 @typy_str_write(i64 %1, i64 %2)\n  br i1 %3, label %raised, label %b1\n"
        ),
        "{body}"
    );
    assert!(!body.contains("alloca"), "{body}");
    assert!(
        ir.contains("declare i1 @typy_str_write(i64, i64)\n"),
        "{ir}"
    );
}

#[test]
fn ord_chr_and_to_int_call_the_runtime_with_a_slot_for_their_value() {
    let mut function = FunctionBuilder::new("round_trip", Ty::Str);
    let text = function.parameter(Ty::Str);
    let (counted, code) = function.add_block(&[Ty::Int]);
    let (named, character) = function.add_block(&[Ty::Str]);
    let (parsed, _) = function.add_block(&[Ty::Int]);
    let (raised, _) = function.add_block(&[]);
    for (operation, operands, ok) in [
        (typy_ir::RaisingOperation::StrOrd, vec![text], counted),
        (typy_ir::RaisingOperation::StrChr, vec![code[0]], named),
        (
            typy_ir::RaisingOperation::StrToInt,
            vec![character[0], code[0]],
            parsed,
        ),
    ] {
        function.terminate(Terminator::Raising {
            operation,
            operands,
            line: 1,
            ok: typy_ir::Successor::new(ok, Vec::new()),
            error: typy_ir::Successor::new(raised, Vec::new()),
        });
        function.switch_to(ok);
    }
    function.terminate(Terminator::Return(Some(character[0])));
    function.switch_to(raised);
    let ir = ir(
        &module(vec![function.finish(Terminator::Propagate)]),
        Mode::Debug,
    );
    for declaration in [
        "declare i1 @typy_str_ord(i64, i64, ptr)\n",
        "declare i1 @typy_str_chr(i64, ptr)\n",
        "declare i1 @typy_str_to_int(i64, i64, i64, ptr)\n",
    ] {
        assert!(ir.contains(declaration), "{declaration}{ir}");
    }
}
