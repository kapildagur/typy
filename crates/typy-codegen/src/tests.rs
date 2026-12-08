use typy_ir::{
    Function, FunctionBuilder, IntBinaryOperation, Module, RuntimeFunction, Successor, Terminator,
    Ty, Value,
};
use typy_lexer::{Integer, Number, decode_number};

use crate::{Emit, Mode, compile};

mod booleans;
mod flow;
mod integers;

/// Returns a module of the functions `functions`.
fn module(functions: Vec<Function>) -> Module {
    let mut module = Module::new();
    for function in functions {
        module.add_function(function);
    }
    module
}

/// Returns the LLVM IR of `module` built in `mode`.
fn ir(module: &Module, mode: Mode) -> String {
    String::from_utf8(compile(module, mode, Emit::LlvmIr)).expect("LLVM IR is text")
}

/// Returns the definition of the function `name` in `ir`, from `define` to its `}`, with
/// its guard of the stack left out, so its body reads as the entry block, as the TyIR's
/// entry block it is; `guard` returns the definition whole.
fn definition(ir: &str, name: &str) -> String {
    let whole = guarded(ir, name);
    let mut lines: Vec<&str> = Vec::new();
    let mut overflow = false;
    for line in whole.lines() {
        if line.starts_with("overflow:") {
            overflow = true;
            lines.pop();
            continue;
        }
        if overflow {
            overflow = !line.is_empty();
            continue;
        }
        let guard = [
            "  %frame = ",
            "  %address = ",
            "  %limit = ",
            "  %deep = ",
            "  br i1 %deep",
            "body:",
        ];
        if !guard.iter().any(|start| line.starts_with(start)) {
            lines.push(line);
        }
    }
    format!("{}\n", lines.join("\n")).replace("%body", "%entry")
}

/// Returns the definition of the function `name` in `ir`, from `define` to its `}`: the
/// line that starts with `define` and names it, as a call names it too.
fn guarded<'ir>(ir: &'ir str, name: &str) -> &'ir str {
    let named = format!(" @{name}(");
    let start = ir
        .match_indices("define ")
        .map(|(at, _)| at)
        .find(|&at| {
            ir[at..]
                .lines()
                .next()
                .is_some_and(|line| line.contains(&named))
        })
        .expect("the function is defined");
    let end = start + ir[start..].find("\n}\n").expect("the definition ends") + 3;
    &ir[start..end]
}

/// Returns the `int` of the Python literal `literal`.
fn integer(literal: &str) -> Integer {
    let Number::Integer(value) = decode_number(literal, 0).value().clone() else {
        panic!("{literal} is an int")
    };
    value
}

/// Returns the function `name`, which returns the constant `build` makes.
fn returning(name: &str, ty: Ty, build: fn(&mut FunctionBuilder) -> typy_ir::Value) -> Function {
    let mut function = FunctionBuilder::new(name, ty);
    let value = build(&mut function);
    function.finish(Terminator::Return(Some(value)))
}

/// Ends the block being built with a call of `function`, which returns `returns`, on
/// line 7, and goes on in a block that takes its result, which it returns; the call's
/// error goes to a block that propagates it.
fn call(
    builder: &mut FunctionBuilder,
    function: &str,
    arguments: Vec<Value>,
    returns: Ty,
) -> Option<Value> {
    let given: Vec<Ty> = (returns != Ty::None)
        .then_some(returns)
        .into_iter()
        .collect();
    let (returned, results) = builder.add_block(&given);
    let (raised, _) = builder.add_block(&[]);
    builder.terminate(Terminator::Call {
        function: function.to_owned(),
        arguments,
        line: 7,
        ok: Successor::new(returned, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    builder.switch_to(raised);
    builder.terminate(Terminator::Propagate);
    builder.switch_to(returned);
    results.first().copied()
}

/// Returns `__main__` of `print(1 + 2)`, as `typy-lower` lowers it.
fn print_sum() -> Module {
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let one = main.const_int(1_u64.into());
    let two = main.const_int(2_u64.into());
    let sum = main.int_binary(IntBinaryOperation::Add, one, two);
    let text = main.str_from_int(sum);
    main.release(sum);
    main.call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    main.release(text);
    let end = main.const_str("\n");
    main.call_runtime(RuntimeFunction::WriteStdout, vec![end]);
    module(vec![main.finish(Terminator::Return(None))])
}

#[test]
fn a_module_is_built_for_x86_64_linux_with_musl() {
    let ir = ir(&print_sum(), Mode::Debug);
    assert!(ir.contains("target triple = \"x86_64-unknown-linux-musl\"\n"));
}

#[test]
fn main_starts_the_runtime_runs_the_module_and_returns_the_status_it_finishes_with() {
    let empty = module(vec![
        FunctionBuilder::new("__main__", Ty::None).finish(Terminator::Return(None)),
    ]);
    let main = ir(&empty, Mode::Debug);
    let main = definition(&main, "main");
    for part in [
        "define i32 @main() section \".text.main\" {\n\
         entry:\n  \
         call void @typy_start()\n  \
         %0 = call i1 @typy.__main__()\n  \
         br i1 %0, label %report, label %finish\n",
        "report:",
        "  call void @typy_report_uncaught()\n  br label %finish\n",
        "finish:",
        "  %1 = call i32 @typy_finish()\n  ret i32 %1\n}\n",
    ] {
        assert!(main.contains(part), "{part}{main}");
    }
}

#[test]
fn a_module_without_a_function_main_has_no_entry() {
    let library = module(vec![
        FunctionBuilder::new("helper", Ty::None).finish(Terminator::Return(None)),
    ]);
    let ir = ir(&library, Mode::Debug);
    assert!(!ir.contains("@main("));
    assert!(!ir.contains("@typy_start"));
}

#[test]
fn a_function_is_internal_named_typy_and_its_name_in_a_section_of_its_own() {
    let library = module(vec![
        FunctionBuilder::new("helper", Ty::None).finish(Terminator::Return(None)),
    ]);
    assert_eq!(
        definition(&ir(&library, Mode::Debug), "typy.helper"),
        "define internal i1 @typy.helper() section \".text.typy.helper\" {\n\
         entry:\n  \
         ret i1 false\n\
         }\n"
    );
}

#[test]
fn each_function_raises_recursion_error_when_its_frame_passes_the_stack_s_limit() {
    let library = module(vec![
        FunctionBuilder::new("helper", Ty::None).finish(Terminator::Return(None)),
    ]);
    let ir = ir(&library, Mode::Debug);
    assert_eq!(
        guarded(&ir, "typy.helper"),
        "define internal i1 @typy.helper() section \".text.typy.helper\" {\n\
         entry:\n  \
         %frame = call ptr @llvm.frameaddress.p0(i32 0)\n  \
         %address = ptrtoint ptr %frame to i64\n  \
         %limit = load i64, ptr @typy_stack_limit, align 8\n  \
         %deep = icmp ult i64 %address, %limit\n  \
         br i1 %deep, label %overflow, label %body\n\
         \n\
         overflow:                                         ; preds = %entry\n  \
         call void @typy_raise_recursion()\n  \
         ret i1 true\n\
         \n\
         body:                                             ; preds = %entry\n  \
         ret i1 false\n\
         }\n"
    );
    assert!(
        ir.contains("@typy_stack_limit = external global i64\n"),
        "{ir}"
    );
}

#[test]
fn a_function_returns_its_value_in_the_layout_of_its_type() {
    let functions = module(vec![
        returning("number", Ty::Int, |function| {
            function.const_int(7_u64.into())
        }),
        returning("text", Ty::Str, |function| function.const_str("ab")),
    ]);
    let ir = ir(&functions, Mode::Debug);
    assert!(
        definition(&ir, "typy.number").contains("define internal { i64, i1 } @typy.number()")
            && definition(&ir, "typy.number").contains("  ret { i64, i1 } { i64 14, i1 false }\n")
    );
    assert!(definition(&ir, "typy.text").contains(
        "  ret { { i64, i64 }, i1 } \
                 { { i64, i64 } { i64 25185, i64 -4467570830351532032 }, i1 false }\n"
    ));
}

#[test]
fn an_int_that_fits_in_63_bits_is_its_value_shifted_left_by_one() {
    for (value, word) in [
        (0, "zeroinitializer"),
        (1, "{ i64 2, i1 false }"),
        ((1 << 62) - 1, "{ i64 9223372036854775806, i1 false }"),
    ] {
        let mut function = FunctionBuilder::new("number", Ty::Int);
        let constant = function.const_int(Integer::from(value));
        let functions = module(vec![function.finish(Terminator::Return(Some(constant)))]);
        let ir = ir(&functions, Mode::Debug);
        assert!(definition(&ir, "typy.number").contains(&format!("  ret {{ i64, i1 }} {word}\n")));
        assert!(!ir.contains("@typy.object"));
    }
}

#[test]
fn a_larger_int_is_the_tagged_address_of_an_immortal_big_integer_aligned_to_its_slot() {
    for (literal, object) in [
        (
            "4611686018427387904",
            "{ i32, i32, i32, i32, [1 x i64] } { i32 -1, i32 1, i32 1, i32 1, \
             [1 x i64] [i64 4611686018427387904] }, align 32",
        ),
        (
            "0x1_0000_0000_0000_0000",
            "{ i32, i32, i32, i32, [2 x i64] } { i32 -1, i32 1, i32 2, i32 2, \
             [2 x i64] [i64 0, i64 1] }, align 32",
        ),
        (
            "0x1_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000_0000",
            "{ i32, i32, i32, i32, [4 x i64] } { i32 -1, i32 1, i32 4, i32 4, \
             [4 x i64] [i64 0, i64 0, i64 0, i64 1] }, align 64",
        ),
    ] {
        let mut function = FunctionBuilder::new("number", Ty::Int);
        let constant = function.const_int(integer(literal));
        let functions = module(vec![function.finish(Terminator::Return(Some(constant)))]);
        let ir = ir(&functions, Mode::Debug);
        assert!(
            ir.contains(&format!(
                "@typy.object.0 = private unnamed_addr constant {object}\n"
            )),
            "{literal}"
        );
        assert!(definition(&ir, "typy.number").contains(
            "  ret { i64, i1 } \
                     { i64 add (i64 ptrtoint (ptr @typy.object.0 to i64), i64 1), i1 false }\n"
        ));
    }
}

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
fn each_object_compiled_in_has_a_name_of_its_own() {
    let mut function = FunctionBuilder::new("__main__", Ty::None);
    for text in [
        "a text of more than 15 bytes",
        "another text of more than 15",
    ] {
        let constant = function.const_str(text);
        function.call_runtime(RuntimeFunction::WriteStdout, vec![constant]);
    }
    let ir = ir(
        &module(vec![function.finish(Terminator::Return(None))]),
        Mode::Debug,
    );
    assert!(ir.contains("@typy.object.0 = private") && ir.contains("@typy.object.1 = private"));
}

#[test]
fn str_from_int_calls_the_runtime_and_a_str_goes_to_it_as_its_two_words() {
    let ir = ir(&print_sum(), Mode::Debug);
    let body = definition(&ir, "typy.__main__");
    assert!(body.contains("  %5 = call { i64, i64 } @typy_str_from_int(i64 %4)\n"));
    assert!(body.contains(
        "  %8 = extractvalue { i64, i64 } %5, 0\n  \
         %9 = extractvalue { i64, i64 } %5, 1\n  \
         call void @typy_write_stdout(i64 %8, i64 %9)\n"
    ));
    assert!(body.contains("  call void @typy_write_stdout(i64 10, i64 -4539628424389459968)\n"));
}

#[test]
fn a_function_of_the_runtime_is_declared_once_and_only_when_called() {
    let ir = ir(&print_sum(), Mode::Debug);
    assert_eq!(
        ir.matches("declare void @typy_write_stdout(i64, i64)\n")
            .count(),
        1
    );
    let empty = module(vec![
        FunctionBuilder::new("__main__", Ty::None).finish(Terminator::Return(None)),
    ]);
    assert!(!self::ir(&empty, Mode::Debug).contains("@typy_write_stdout"));
}

#[test]
fn release_of_an_int_calls_the_runtime_only_when_its_lowest_bit_is_set() {
    let ir = ir(&print_sum(), Mode::Debug);
    assert!(definition(&ir, "typy.__main__").contains(
        "  %6 = and i64 %4, 1\n  \
         %7 = icmp ne i64 %6, 0\n  \
         br i1 %7, label %release.runtime, label %release.done\n\
         \n\
         release.runtime:                                  ; preds = %int.add.done\n  \
         call void @typy_int_release(i64 %4)\n  \
         br label %release.done\n"
    ));
}

#[test]
fn release_of_a_str_calls_the_runtime_only_when_its_second_word_is_not_negative() {
    let ir = ir(&print_sum(), Mode::Debug);
    assert!(definition(&ir, "typy.__main__").contains(
        "  %10 = extractvalue { i64, i64 } %5, 1\n  \
         %11 = icmp sge i64 %10, 0\n  \
         br i1 %11, label %release.runtime1, label %release.done2\n\
         \n\
         release.runtime1:                                 ; preds = %release.done\n  \
         %12 = extractvalue { i64, i64 } %5, 0\n  \
         %13 = extractvalue { i64, i64 } %5, 1\n  \
         call void @typy_str_release(i64 %12, i64 %13)\n"
    ));
}

#[test]
fn release_mode_adds_constants_while_it_compiles() {
    let ir = ir(&print_sum(), Mode::Release);
    assert!(ir.contains("call { i64, i64 } @typy_str_from_int(i64 6)\n"));
    assert!(!ir.contains("llvm.sadd.with.overflow"));
}

#[test]
fn debug_mode_keeps_each_instruction() {
    let ir = ir(&print_sum(), Mode::Debug);
    assert!(ir.contains("@llvm.sadd.with.overflow.i64(i64 2, i64 4)"));
    assert!(!ir.contains("optsize"));
}

#[test]
fn release_small_mode_marks_each_function_for_size() {
    let ir = ir(&print_sum(), Mode::ReleaseSmall);
    let group = ir
        .lines()
        .find_map(|line| line.strip_prefix("define i32 @main() local_unnamed_addr "))
        .and_then(|rest| rest.split(' ').next())
        .expect("main is defined with its attributes");
    assert!(
        ir.contains(&format!("attributes {group} = {{ minsize optsize }}\n")),
        "{ir}"
    );
    assert!(!self::ir(&print_sum(), Mode::Release).contains("optsize"));
}

#[test]
fn an_object_is_a_relocatable_elf_file_for_x86_64() {
    let object = compile(&print_sum(), Mode::Release, Emit::Object);
    assert_eq!(&object[..4], b"\x7fELF");
    // A 64-bit, little-endian file; its type and machine follow the identification.
    assert_eq!((object[4], object[5]), (2, 1));
    assert_eq!(
        u16::from_le_bytes([object[16], object[17]]),
        1,
        "relocatable"
    );
    assert_eq!(u16::from_le_bytes([object[18], object[19]]), 62, "x86-64");
}

#[test]
fn assembly_is_the_text_of_the_code() {
    let assembly = String::from_utf8(compile(&print_sum(), Mode::Release, Emit::Assembly))
        .expect("assembly is text");
    assert!(assembly.contains("\nmain:\n"));
    assert!(assembly.contains("callq\ttypy_start"));
}

#[test]
fn a_module_compiles_to_the_same_bytes_each_time() {
    for mode in [Mode::Debug, Mode::Release, Mode::ReleaseSmall] {
        for emit in [Emit::Object, Emit::Assembly, Emit::LlvmIr] {
            assert_eq!(
                compile(&print_sum(), mode, emit),
                compile(&print_sum(), mode, emit),
                "{mode:?} {emit:?}"
            );
        }
    }
}

/// Returns `__main__` storing 7 and then a sum into `total`, retaining what it reads of
/// it, and clearing it, with `name`, a `str` global.
fn globals() -> Module {
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let seven = main.const_int(7_u64.into());
    main.global_store("total", seven);
    let total = main.global_load("total", Ty::Int);
    main.retain(total);
    let sum = main.int_binary(IntBinaryOperation::Add, total, seven);
    main.release(total);
    main.global_store("total", sum);
    let text = main.const_str("a text longer than fifteen");
    main.retain(text);
    main.global_store("name", text);
    main.global_clear("name");
    main.global_clear("total");
    let mut module = Module::new();
    module.add_global("total", Ty::Int);
    module.add_global("name", Ty::Str);
    module.add_function(main.finish(Terminator::Return(None)));
    module
}

#[test]
fn a_global_is_its_value_and_whether_it_is_set_each_internal_and_zero() {
    let ir = ir(&globals(), Mode::Debug);
    for declaration in [
        "@typy.global.total = internal global i64 0\n",
        "@typy.global.total.set = internal global i1 false\n",
        "@typy.global.name = internal global { i64, i64 } zeroinitializer\n",
        "@typy.global.name.set = internal global i1 false\n",
    ] {
        assert!(ir.contains(declaration), "{declaration}{ir}");
    }
}

#[test]
fn a_store_releases_the_old_value_when_the_global_is_set_then_moves_the_new_one_in() {
    let ir = ir(&globals(), Mode::Debug);
    let body = definition(&ir, "typy.__main__");
    assert!(
        body.starts_with(
            "define internal i1 @typy.__main__() section \".text.typy.__main__\" {\n\
             entry:\n  \
             %0 = load i1, ptr @typy.global.total.set, align 1\n  \
             br i1 %0, label %global.release, label %global.done\n\
             \n\
             global.release:                                   ; preds = %entry\n  \
             %1 = load i64, ptr @typy.global.total, align 8\n  \
             %2 = and i64 %1, 1\n  \
             %3 = icmp ne i64 %2, 0\n  \
             br i1 %3, label %release.runtime, label %release.done\n"
        ),
        "{body}"
    );
    assert!(
        body.contains(
            "global.done:                                      ; preds = %release.done, %entry\n  \
         store i64 14, ptr @typy.global.total, align 8\n  \
         store i1 true, ptr @typy.global.total.set, align 1\n  \
         %4 = load i64, ptr @typy.global.total, align 8\n"
        ),
        "{body}"
    );
}

#[test]
fn a_retain_calls_the_runtime_only_for_a_reference() {
    let ir = ir(&globals(), Mode::Debug);
    let body = definition(&ir, "typy.__main__");
    // LLVM lays out blocks in the order they are made, so the call follows later.
    assert!(
        body.contains(
            "  %5 = and i64 %4, 1\n  \
             %6 = icmp ne i64 %5, 0\n  \
             br i1 %6, label %retain.runtime, label %retain.done\n"
        ),
        "{body}"
    );
    assert!(
        body.contains(
            "retain.runtime:                                   ; preds = %global.done\n  \
             call void @typy_int_retain(i64 %4)\n"
        ),
        "{body}"
    );
    assert!(
        body.contains(
            "call void @typy_str_retain(i64 ptrtoint (ptr @typy.object.0 to i64), i64 26)\n"
        ),
        "{body}"
    );
}

#[test]
fn a_clear_releases_the_value_when_the_global_is_set_and_unsets_it() {
    let ir = ir(&globals(), Mode::Debug);
    let body = definition(&ir, "typy.__main__");
    assert!(body.contains("call void @typy_str_release(i64 %"), "{body}");
    assert!(
        body.contains("store i1 false, ptr @typy.global.name.set, align 1\n"),
        "{body}"
    );
    assert!(
        body.contains("  store i1 false, ptr @typy.global.total.set, align 1\n  ret i1 false\n"),
        "{body}"
    );
}

/// Returns `__main__` calling `add` and `show`, which come after it in the module.
fn functions() -> Module {
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let one = main.const_int(1_u64.into());
    let two = call(&mut main, "add", vec![one, one], Ty::Int).expect("a result");
    let text = main.str_from_int(two);
    call(&mut main, "show", vec![text], Ty::None);
    main.release(text);
    let mut add = FunctionBuilder::new("add", Ty::Int);
    let left = add.parameter(Ty::Int);
    let right = add.parameter(Ty::Int);
    let sum = add.int_binary(IntBinaryOperation::Add, left, right);
    let mut show = FunctionBuilder::new("show", Ty::None);
    let shown = show.parameter(Ty::Str);
    show.call_runtime(RuntimeFunction::WriteStdout, vec![shown]);
    module(vec![
        main.finish(Terminator::Return(None)),
        add.finish(Terminator::Return(Some(sum))),
        show.finish(Terminator::Return(None)),
    ])
}

#[test]
fn a_function_takes_its_parameters_as_values_and_a_call_may_precede_its_definition() {
    let ir = ir(&functions(), Mode::Debug);
    assert!(
        definition(&ir, "typy.add").starts_with(
            "define internal { i64, i1 } @typy.add(i64 %0, i64 %1) section \".text.typy.add\" {\n"
        ),
        "{ir}"
    );
    assert!(
        definition(&ir, "typy.show").contains(
            "  %1 = extractvalue { i64, i64 } %0, 0\n  \
             %2 = extractvalue { i64, i64 } %0, 1\n  \
             call void @typy_write_stdout(i64 %1, i64 %2)\n"
        ),
        "{ir}"
    );
    let main = definition(&ir, "typy.__main__");
    for part in [
        "  %0 = call { i64, i1 } @typy.add(i64 2, i64 2)\n  \
         %1 = extractvalue { i64, i1 } %0, 0\n  \
         %2 = extractvalue { i64, i1 } %0, 1\n  \
         br i1 %2, label %raised, label %b1\n",
        "  %3 = phi i64 [ %1, %entry ]\n",
        "  %5 = call i1 @typy.show({ i64, i64 } %4)\n  br i1 %5, label %raised1, label %b3\n",
        "raised:                                           ; preds = %entry\n  \
         call void @typy_traceback_add(ptr @typy.site.2)\n  \
         br label %b2\n",
    ] {
        assert!(main.contains(part), "{part}{main}");
    }
}

#[test]
fn a_call_that_raised_adds_its_site_of_the_source_function_and_line_to_the_traceback() {
    let mut functions = functions();
    let mut twice = FunctionBuilder::new("twice", Ty::Int);
    let two = twice.const_int(2_u64.into());
    let four = call(&mut twice, "add", vec![two, two], Ty::Int).expect("a result");
    functions.add_function(twice.finish(Terminator::Return(Some(four))));
    functions.set_source("/home/ada/sum.py");
    let ir = ir(&functions, Mode::Debug);
    for part in [
        "@typy.text.0 = private unnamed_addr constant [16 x i8] c\"/home/ada/sum.py\"\n",
        "@typy.text.1 = private unnamed_addr constant [8 x i8] c\"<module>\"\n",
        "@typy.site.2 = private unnamed_addr constant { ptr, i64, ptr, i64, i32 } \
         { ptr @typy.text.0, i64 16, ptr @typy.text.1, i64 8, i32 7 }\n",
        "declare void @typy_traceback_add(ptr)\n",
        "c\"twice\"",
    ] {
        assert!(ir.contains(part), "{part}{ir}");
    }
}

#[test]
fn raise_passes_the_class_and_message_to_the_runtime_then_adds_its_site() {
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let (raised, _) = main.add_block(&[]);
    main.terminate(Terminator::Raise {
        class: "ValueError".to_owned(),
        message: "range() arg 3 must not be zero".to_owned(),
        line: 2,
        error: Successor::new(raised, Vec::new()),
    });
    main.switch_to(raised);
    let ir = ir(
        &module(vec![main.finish(Terminator::Propagate)]),
        Mode::Debug,
    );
    let body = definition(&ir, "typy.__main__");
    for part in [
        "@typy.text.0 = private unnamed_addr constant [10 x i8] c\"ValueError\"\n",
        "@typy.text.1 = private unnamed_addr constant [30 x i8] c\"range() arg 3 must not be zero\"\n",
        "declare void @typy_raise(ptr, i64, ptr, i64)\n",
    ] {
        assert!(ir.contains(part), "{part}{ir}");
    }
    assert!(
        body.contains(
            "  call void @typy_raise(ptr @typy.text.0, i64 10, ptr @typy.text.1, i64 30)\n  \
             call void @typy_traceback_add(ptr @typy.site."
        ),
        "{body}"
    );
}

#[test]
fn propagate_returns_the_bit_set_with_no_result() {
    let failing = module(vec![
        FunctionBuilder::new("number", Ty::Int).finish(Terminator::Propagate),
        FunctionBuilder::new("nothing", Ty::None).finish(Terminator::Propagate),
    ]);
    let ir = ir(&failing, Mode::Debug);
    assert!(
        definition(&ir, "typy.number").contains("  ret { i64, i1 } { i64 0, i1 true }\n"),
        "{ir}"
    );
    assert!(
        definition(&ir, "typy.nothing").contains("  ret i1 true\n"),
        "{ir}"
    );
}

#[test]
fn release_mode_inlines_a_small_function_and_adds_its_constants() {
    let ir = ir(&functions(), Mode::Release);
    assert!(!ir.contains("@typy.add"), "{ir}");
    assert!(ir.contains("@typy_str_from_int(i64 4)"), "{ir}");
}

#[test]
fn a_bool_is_a_bit_and_its_str_one_of_two_inline_texts() {
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let yes = main.const_bool(true);
    main.global_store("flag", yes);
    let flag = main.global_load("flag", Ty::Bool);
    main.retain(flag);
    let text = call(&mut main, "negate", vec![flag], Ty::Str).expect("a result");
    main.release(flag);
    main.call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    let mut negate = FunctionBuilder::new("negate", Ty::Str);
    let value = negate.parameter(Ty::Bool);
    let text = negate.str_from_bool(value);
    let no = negate.const_bool(false);
    negate.release(no);
    let mut module = module(vec![
        main.finish(Terminator::Return(None)),
        negate.finish(Terminator::Return(Some(text))),
    ]);
    module.add_global("flag", Ty::Bool);
    let ir = ir(&module, Mode::Debug);
    assert!(
        ir.contains("@typy.global.flag = internal global i1 false\n"),
        "{ir}"
    );
    assert!(
        ir.contains("  store i1 true, ptr @typy.global.flag, align 1\n"),
        "{ir}"
    );
    assert_eq!(
        definition(&ir, "typy.negate"),
        "define internal { { i64, i64 }, i1 } @typy.negate(i1 %0) \
         section \".text.typy.negate\" {\n\
         entry:\n  \
         %1 = select i1 %0, { i64, i64 } { i64 1702195796, i64 -4323455642275676160 }, \
         { i64, i64 } { i64 435728179526, i64 -4251398048237748224 }\n  \
         %2 = insertvalue { { i64, i64 }, i1 } poison, { i64, i64 } %1, 0\n  \
         %3 = insertvalue { { i64, i64 }, i1 } %2, i1 false, 1\n  \
         ret { { i64, i64 }, i1 } %3\n\
         }\n"
    );
}
