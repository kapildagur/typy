//! Tests of the crate: the public API is exactly the names the design documents; the
//! builder, the verifier and the text form, through the public API.

mod blocks;

use crate::builder::FunctionBuilder;
use crate::instructions::{Instruction, Successor, Terminator};
use crate::module::Module;
use crate::operations::{
    Comparison, IntBinaryOperation, IntUnaryOperation, RaisingOperation, RuntimeFunction,
};
use crate::types::Ty;
use crate::verify::verify;

/// The names the crate root exports, which section 3 of TyIR's design documents.
const PUBLIC_NAMES: [&str; 6] = [
    "builder::FunctionBuilder",
    "instructions::{Instruction, Successor, Terminator}",
    "module::{Block, Function, Global, Module}",
    "operations::{Comparison, IntBinaryOperation, IntComparison, IntUnaryOperation, RaisingOperation, RuntimeFunction}",
    "types::{BlockId, Ty, Value}",
    "verify::verify",
];

/// Returns each name `lib.rs` makes public, as `module::Name`, from its `pub use`
/// statements, whichever lines they take.
fn exported_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for statement in include_str!("lib.rs").split("pub use ").skip(1) {
        let statement: String = statement[..statement.find(';').expect("a `;`")]
            .split_whitespace()
            .collect();
        names.extend(flattened(&statement));
    }
    names.sort_unstable();
    names
}

/// Returns `module::{A, B}` as `module::A` and `module::B`, and `module::A` as itself.
fn flattened(statement: &str) -> Vec<String> {
    match statement.split_once("::{") {
        Some((module, list)) => list
            .trim_end_matches('}')
            .split(',')
            .filter(|name| !name.is_empty())
            .map(|name| format!("{module}::{name}"))
            .collect(),
        None => vec![statement.to_owned()],
    }
}

#[test]
fn the_public_api_is_the_documented_list_of_names() {
    let mut documented: Vec<String> = PUBLIC_NAMES
        .iter()
        .flat_map(|&name| flattened(&name.replace(' ', "")))
        .collect();
    documented.sort_unstable();
    assert_eq!(exported_names(), documented);
}

#[test]
fn a_built_function_keeps_its_name_values_and_blocks() {
    let mut builder = FunctionBuilder::new("answer", Ty::Int);
    let value = builder.const_int(42.into());
    let function = builder.finish(Terminator::Return(Some(value)));
    assert_eq!(function.name(), "answer");
    assert_eq!(function.returns(), &Ty::Int);
    assert_eq!(function.ty(value), &Ty::Int);
    let [block] = function.blocks() else {
        panic!("one block");
    };
    assert_eq!(
        block.instructions(),
        [Instruction::ConstInt {
            result: value,
            value: 42.into()
        }]
    );
    assert_eq!(block.terminator(), &Terminator::Return(Some(value)));
    let mut module = Module::new();
    module.add_function(function.clone());
    assert_eq!(module.functions(), [function]);
    assert_eq!(RuntimeFunction::WriteStdout.parameters(), [Ty::Str]);
}

#[test]
fn the_program_of_the_first_slice_has_its_text() {
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let one = main.const_int(1.into());
    let two = main.const_int(2.into());
    let sum = main.int_binary(IntBinaryOperation::Add, one, two);
    let text = main.str_from_int(sum);
    main.release(sum);
    main.call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    main.release(text);
    let mut module = Module::new();
    module.add_function(main.finish(Terminator::Return(None)));
    assert_eq!(verify(&module), Vec::<String>::new());
    assert_eq!(
        module.text(),
        "function @__main__() -> None {\nb0:\n  %0 = const.int 1\n  %1 = const.int 2\n  \
         %2 = int.add %0, %1\n  %3 = str.from_int %2\n  release %2\n  \
         call.runtime @typy_write_stdout(%3)\n  release %3\n  return\n}\n"
    );
}

#[test]
fn each_instruction_and_terminator_has_its_text() {
    let mut first = FunctionBuilder::new("first", Ty::Str);
    let text = first.const_str("a \"line\"\n");
    let mut second = FunctionBuilder::new("second", Ty::None);
    second.call_runtime(RuntimeFunction::WriteStdout, Vec::new());
    let mut module = Module::new();
    module.add_function(first.finish(Terminator::Return(Some(text))));
    module.add_function(second.finish(Terminator::Return(None)));
    assert_eq!(
        module.text(),
        "function @first() -> Str {\nb0:\n  %0 = const.str \"a \\\"line\\\"\\n\"\n  return %0\n}\n\n\
         function @second() -> None {\nb0:\n  call.runtime @typy_write_stdout()\n  return\n}\n"
    );
}

/// Returns what the verifier finds in a module of `function` alone.
fn found(function: crate::module::Function) -> Vec<String> {
    let mut module = Module::new();
    module.add_function(function);
    verify(&module)
}

#[test]
fn each_int_operation_is_written_with_its_name() {
    for (operation, name) in [
        (IntBinaryOperation::Add, "add"),
        (IntBinaryOperation::Sub, "sub"),
        (IntBinaryOperation::Mul, "mul"),
        (IntBinaryOperation::And, "and"),
        (IntBinaryOperation::Or, "or"),
        (IntBinaryOperation::Xor, "xor"),
        (IntBinaryOperation::Min, "min"),
        (IntBinaryOperation::Max, "max"),
    ] {
        let mut builder = FunctionBuilder::new("f", Ty::Int);
        let seven = builder.const_int(7.into());
        let result = builder.int_binary(operation, seven, seven);
        let function = builder.finish(Terminator::Return(Some(result)));
        let mut module = Module::new();
        module.add_function(function);
        assert_eq!(verify(&module), Vec::<String>::new());
        assert!(
            module
                .text()
                .contains(&format!("  %1 = int.{name} %0, %0\n")),
            "{name}"
        );
    }
}

#[test]
fn each_unary_int_operation_is_written_with_its_name_and_takes_an_int() {
    for (operation, name) in [
        (IntUnaryOperation::Neg, "neg"),
        (IntUnaryOperation::Invert, "invert"),
        (IntUnaryOperation::Abs, "abs"),
    ] {
        let mut builder = FunctionBuilder::new("f", Ty::Int);
        let seven = builder.const_int(7.into());
        let result = builder.int_unary(operation, seven);
        let text = builder.const_str("x");
        builder.int_unary(operation, text);
        let function = builder.finish(Terminator::Return(Some(result)));
        let mut module = Module::new();
        module.add_function(function);
        assert!(
            module.text().contains(&format!("  %1 = int.{name} %0\n")),
            "{name}"
        );
        assert_eq!(
            verify(&module),
            [format!(
                "function @f, block b0, instruction 3: int.{name} takes Int for %2, and %2 is Str"
            )]
        );
    }
}

#[test]
fn each_int_comparison_is_written_with_its_name_gives_a_bool_and_takes_ints() {
    for (comparison, name) in [
        (Comparison::Eq, "eq"),
        (Comparison::Ne, "ne"),
        (Comparison::Lt, "lt"),
        (Comparison::Le, "le"),
        (Comparison::Gt, "gt"),
        (Comparison::Ge, "ge"),
    ] {
        let mut builder = FunctionBuilder::new("f", Ty::Bool);
        let seven = builder.const_int(7.into());
        let result = builder.int_compare(comparison, seven, seven);
        let text = builder.const_str("x");
        builder.int_compare(comparison, text, seven);
        let function = builder.finish(Terminator::Return(Some(result)));
        assert_eq!(function.ty(result), &Ty::Bool);
        let mut module = Module::new();
        module.add_function(function);
        assert!(
            module
                .text()
                .contains(&format!("  %1 = int.{name} %0, %0\n")),
            "{name}"
        );
        assert_eq!(
            verify(&module),
            [format!(
                "function @f, block b0, instruction 3: int.{name} takes Int for %2, and %2 is Str"
            )]
        );
    }
}

#[test]
fn an_operand_of_another_type_is_reported_with_its_place() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let text = builder.const_str("x");
    let number = builder.const_int(1.into());
    builder.int_binary(IntBinaryOperation::Add, number, text);
    builder.str_from_int(text);
    assert_eq!(
        found(builder.finish(Terminator::Return(None))),
        [
            "function @f, block b0, instruction 2: int.add takes Int for %0, and %0 is Str",
            "function @f, block b0, instruction 3: str.from_int takes Int for %0, and %0 is Str",
        ]
    );
}

#[test]
fn a_value_used_before_it_is_defined_or_from_another_function_is_reported() {
    let mut other = FunctionBuilder::new("other", Ty::None);
    for _ in 0..3 {
        other.const_int(0.into());
    }
    let foreign = other.const_int(0.into());
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let early = builder.const_int(1.into());
    builder.release(foreign);
    builder.release(early);
    builder.str_from_int(foreign);
    assert_eq!(
        found(builder.finish(Terminator::Return(None))),
        [
            "function @f, block b0, instruction 1: %3 is used before it is defined",
            "function @f, block b0, instruction 3: %3 is used before it is defined",
        ]
    );
}

#[test]
fn a_runtime_call_with_the_wrong_arguments_is_reported() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let number = builder.const_int(1.into());
    builder.call_runtime(RuntimeFunction::WriteStdout, vec![number]);
    builder.call_runtime(RuntimeFunction::WriteStdout, Vec::new());
    assert_eq!(
        found(builder.finish(Terminator::Return(None))),
        [
            "function @f, block b0, instruction 1: typy_write_stdout takes Str for %0, and %0 is Int",
            "function @f, block b0, instruction 2: @typy_write_stdout takes 1 arguments, and is given 0",
        ]
    );
}

#[test]
fn a_return_of_another_type_or_of_no_value_is_reported() {
    let mut builder = FunctionBuilder::new("f", Ty::Int);
    let text = builder.const_str("x");
    assert_eq!(
        found(builder.finish(Terminator::Return(Some(text)))),
        ["function @f, block b0, terminator: return takes Int for %0, and %0 is Str"]
    );
    let builder = FunctionBuilder::new("g", Ty::Int);
    assert_eq!(
        found(builder.finish(Terminator::Return(None))),
        ["function @g, block b0, terminator: return gives no value, and the function returns Int"]
    );
}

#[test]
fn a_module_with_globals_writes_them_before_its_functions() {
    let mut builder = FunctionBuilder::new("__main__", Ty::None);
    let one = builder.const_int(1.into());
    builder.global_store("total", one);
    let total = builder.global_load("total", Ty::Int);
    builder.retain(total);
    builder.release(total);
    builder.global_clear("total");
    let mut module = Module::new();
    module.add_global("total", Ty::Int);
    module.add_function(builder.finish(Terminator::Return(None)));
    assert_eq!(verify(&module), Vec::<String>::new());
    assert_eq!(
        module
            .global("total")
            .map(|global| (global.name(), global.ty())),
        Some(("total", &Ty::Int))
    );
    assert_eq!(module.globals().len(), 1);
    assert_eq!(module.global("count"), None);
    assert_eq!(
        module.text(),
        "global @total: Int\n\
         \n\
         function @__main__() -> None {\n\
         b0:\n  \
         %0 = const.int 1\n  \
         global.store @total, %0\n  \
         %1 = global.load @total\n  \
         retain %1\n  \
         release %1\n  \
         global.clear @total\n  \
         return\n\
         }\n"
    );
}

#[test]
fn a_global_named_twice_or_of_none_and_a_use_of_another_type_or_no_global_are_reported() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let text = builder.const_str("x");
    builder.global_store("total", text);
    builder.global_load("total", Ty::Str);
    builder.global_store("count", text);
    builder.global_load("count", Ty::Int);
    builder.global_clear("count");
    let mut module = Module::new();
    module.add_global("total", Ty::Int);
    module.add_global("total", Ty::Int);
    module.add_global("nothing", Ty::None);
    module.add_function(builder.finish(Terminator::Return(None)));
    assert_eq!(
        verify(&module),
        [
            "global @total: the module has another of its name",
            "global @nothing: None takes no storage",
            "function @f, block b0, instruction 1: global.store takes Int for %0, and %0 is Str",
            "function @f, block b0, instruction 2: global.load gives Int for %1, and %1 is Str",
            "function @f, block b0, instruction 3: @count is no global of the module",
            "function @f, block b0, instruction 4: @count is no global of the module",
            "function @f, block b0, instruction 5: @count is no global of the module",
        ]
    );
}

#[test]
fn a_function_takes_parameters_and_a_call_passes_arguments_and_gives_its_result() {
    let mut add = FunctionBuilder::new("add", Ty::Int);
    let left = add.parameter(Ty::Int);
    let right = add.parameter(Ty::Int);
    let sum = add.int_binary(IntBinaryOperation::Add, left, right);
    let add = add.finish(Terminator::Return(Some(sum)));
    assert_eq!(add.parameters(), [left, right]);
    let mut show = FunctionBuilder::new("show", Ty::None);
    let text = show.parameter(Ty::Str);
    show.call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    let show = show.finish(Terminator::Return(None));
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let one = main.const_int(1.into());
    let (returned, results) = main.add_block(&[Ty::Int]);
    let (raised, _) = main.add_block(&[]);
    main.terminate(call("add", vec![one, one], 3, returned, raised));
    main.switch_to(raised);
    main.terminate(Terminator::Propagate);
    main.switch_to(returned);
    let text = main.str_from_int(results[0]);
    let (shown, _) = main.add_block(&[]);
    let (failed, _) = main.add_block(&[]);
    main.terminate(call("show", vec![text], 4, shown, failed));
    main.switch_to(failed);
    main.terminate(Terminator::Propagate);
    main.switch_to(shown);
    let mut module = Module::new();
    assert_eq!(module.source(), "");
    module.set_source("/home/ada/sum.py");
    for function in [add, show, main.finish(Terminator::Return(None))] {
        module.add_function(function);
    }
    assert_eq!(verify(&module), Vec::<String>::new());
    assert_eq!(module.source(), "/home/ada/sum.py");
    assert_eq!(
        module.function("add").map(crate::module::Function::name),
        Some("add")
    );
    assert_eq!(module.function("missing"), None);
    assert_eq!(
        module.text(),
        "source \"/home/ada/sum.py\"\n\
         \n\
         function @add(%0: Int, %1: Int) -> Int {\n\
         b0:\n  \
         %2 = int.add %0, %1\n  \
         return %2\n\
         }\n\
         \n\
         function @show(%0: Str) -> None {\n\
         b0:\n  \
         call.runtime @typy_write_stdout(%0)\n  \
         return\n\
         }\n\
         \n\
         function @__main__() -> None {\n\
         b0:\n  \
         %0 = const.int 1\n  \
         call @add(%0, %0) line 3, ok b1(), error b2()\n\
         b1(%1: Int):\n  \
         %2 = str.from_int %1\n  \
         call @show(%2) line 4, ok b3(), error b4()\n\
         b2:\n  \
         propagate\n\
         b3:\n  \
         return\n\
         b4:\n  \
         propagate\n\
         }\n"
    );
}

/// Returns `call @function(arguments) line LINE, ok OK(), error ERROR()`.
fn call(
    function: &str,
    arguments: Vec<crate::Value>,
    line: u32,
    ok: crate::BlockId,
    error: crate::BlockId,
) -> Terminator {
    Terminator::Call {
        function: function.to_owned(),
        arguments,
        line,
        ok: Successor::new(ok, Vec::new()),
        error: Successor::new(error, Vec::new()),
    }
}

/// Returns `int.OPERATION left, right line 2, ok OK(), error ERROR()`.
fn raising(
    operation: RaisingOperation,
    (left, right): (crate::Value, crate::Value),
    ok: crate::BlockId,
    error: crate::BlockId,
) -> Terminator {
    Terminator::Raising {
        operation,
        operands: vec![left, right],
        line: 2,
        ok: Successor::new(ok, Vec::new()),
        error: Successor::new(error, Vec::new()),
    }
}

#[test]
fn each_raising_int_operation_is_written_with_its_name_and_gives_its_ok_block_an_int() {
    for (operation, name) in [
        (RaisingOperation::IntLshift, "int.lshift"),
        (RaisingOperation::IntRshift, "int.rshift"),
        (RaisingOperation::IntFloordiv, "int.floordiv"),
        (RaisingOperation::IntMod, "int.mod"),
    ] {
        let mut builder = FunctionBuilder::new("f", Ty::Int);
        let one = builder.const_int(1.into());
        let (shifted, results) = builder.add_block(&[Ty::Int]);
        let (raised, _) = builder.add_block(&[]);
        builder.terminate(raising(operation, (one, one), shifted, raised));
        builder.switch_to(raised);
        builder.terminate(Terminator::Propagate);
        builder.switch_to(shifted);
        let mut module = Module::new();
        module.add_function(builder.finish(Terminator::Return(Some(results[0]))));
        assert_eq!(verify(&module), Vec::<String>::new());
        assert!(
            module.text().contains(&format!(
                "  {name} %0, %0 line 2, ok b1(), error b2()\nb1(%1: Int):\n"
            )),
            "{}",
            module.text()
        );
    }
}

#[test]
fn raise_names_the_class_message_and_line_and_goes_to_its_error_block() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let (raised, _) = builder.add_block(&[]);
    builder.terminate(Terminator::Raise {
        class: "ValueError".to_owned(),
        message: "range() arg 3 must not be zero".to_owned(),
        line: 3,
        error: Successor::new(raised, Vec::new()),
    });
    builder.switch_to(raised);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Propagate));
    assert_eq!(verify(&module), Vec::<String>::new());
    assert_eq!(
        module.text(),
        "function @f() -> None {\nb0:\n  \
         raise ValueError \"range() arg 3 must not be zero\" line 3, error b1()\nb1:\n  \
         propagate\n}\n"
    );
    let mut wrong = FunctionBuilder::new("g", Ty::None);
    let (taking, _) = wrong.add_block(&[Ty::Int]);
    wrong.terminate(Terminator::Raise {
        class: "ValueError".to_owned(),
        message: String::new(),
        line: 1,
        error: Successor::new(taking, Vec::new()),
    });
    wrong.switch_to(taking);
    let mut module = Module::new();
    module.add_function(wrong.finish(Terminator::Propagate));
    assert_eq!(
        verify(&module),
        ["function @g, block b0, terminator: raise gives b1 0 arguments, and it takes 1"]
    );
}

#[test]
fn a_raising_int_operation_that_breaks_a_rule_is_reported() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let text = builder.const_str("x");
    let (shifted, _) = builder.add_block(&[Ty::Str]);
    let (raised, _) = builder.add_block(&[]);
    builder.terminate(raising(
        RaisingOperation::IntLshift,
        (text, text),
        shifted,
        raised,
    ));
    builder.switch_to(raised);
    builder.terminate(Terminator::Propagate);
    builder.switch_to(shifted);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(None)));
    assert_eq!(
        verify(&module),
        [
            "function @f, block b0, terminator: int.lshift takes Int for %0, and %0 is Str",
            "function @f, block b0, terminator: int.lshift takes Int for %0, and %0 is Str",
            "function @f, block b0, terminator: int.lshift gives b1 Int for %1, and %1 is Str",
        ]
    );
    let mut short = FunctionBuilder::new("g", Ty::Int);
    let one = short.const_int(1.into());
    let (shifted, results) = short.add_block(&[Ty::Int]);
    let (raised, _) = short.add_block(&[]);
    short.terminate(Terminator::Raising {
        operation: RaisingOperation::IntLshift,
        operands: vec![one],
        line: 1,
        ok: Successor::new(shifted, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    });
    short.switch_to(raised);
    short.terminate(Terminator::Propagate);
    short.switch_to(shifted);
    let mut module = Module::new();
    module.add_function(short.finish(Terminator::Return(Some(results[0]))));
    assert_eq!(
        verify(&module),
        ["function @g, block b0, terminator: int.lshift takes 2 operands, and is given 1"]
    );
}

#[test]
fn a_call_or_a_function_that_breaks_a_rule_is_reported() {
    let mut twice = FunctionBuilder::new("twice", Ty::Int);
    twice.parameter(Ty::None);
    let other = FunctionBuilder::new("twice", Ty::None).finish(Terminator::Return(None));
    let zero = twice.const_int(0.into());
    let twice = twice.finish(Terminator::Return(Some(zero)));
    let mut main = FunctionBuilder::new("__main__", Ty::None);
    let text = main.const_str("x");
    let (as_text, _) = main.add_block(&[Ty::Str]);
    let (raised, _) = main.add_block(&[]);
    main.terminate(call("twice", vec![text, text], 2, as_text, raised));
    main.switch_to(as_text);
    let (nothing, _) = main.add_block(&[]);
    main.terminate(call("twice", Vec::new(), 3, nothing, raised));
    main.switch_to(nothing);
    let (kept, _) = main.add_block(&[Ty::Int]);
    main.terminate(call("missing", Vec::new(), 4, kept, raised));
    main.switch_to(kept);
    main.terminate(Terminator::Return(None));
    main.switch_to(raised);
    let mut module = Module::new();
    for function in [twice, other, main.finish(Terminator::Propagate)] {
        module.add_function(function);
    }
    assert_eq!(
        verify(&module),
        [
            "function @twice: parameter %0 is None, which takes no storage",
            "function @twice: the module has another of its name",
            "function @__main__, block b0, terminator: @twice takes 1 arguments, and is given 2",
            "function @__main__, block b0, terminator: twice takes None for %0, and %0 is Str",
            "function @__main__, block b0, terminator: call gives b1 Int for %1, and %1 is Str",
            "function @__main__, block b1, terminator: @twice takes 1 arguments, and is given 0",
            "function @__main__, block b1, terminator: call gives b3 1 arguments, and it takes 0",
            "function @__main__, block b3, terminator: @missing is no function of the module",
            "function @__main__, block b3, terminator: call gives b4 0 arguments, and it takes 1",
        ]
    );
}

#[test]
fn a_bool_is_a_constant_and_its_str_is_true_or_false() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let yes = builder.const_bool(true);
    let no = builder.const_bool(false);
    let text = builder.str_from_bool(yes);
    builder.call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    builder.str_from_bool(text);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(None)));
    assert_eq!(
        verify(&module),
        ["function @f, block b0, instruction 4: str.from_bool takes Bool for %2, and %2 is Str"]
    );
    assert_eq!(module.functions()[0].ty(no), &Ty::Bool);
    assert!(
        module
            .text()
            .contains("  %0 = const.bool True\n  %1 = const.bool False\n  %2 = str.from_bool %0\n")
    );
}

#[test]
fn a_str_constant_with_a_lone_surrogate_is_written_with_it_escaped() {
    let typy_lexer::StringValue::Text(text) =
        typy_lexer::decode_string(r#""a\ud800""#, 0).value().clone()
    else {
        panic!("a str literal")
    };
    let mut builder = FunctionBuilder::new("f", Ty::Str);
    let value = builder.const_str(text);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(value))));
    assert!(
        module.text().contains("  %0 = const.str \"a\\u{d800}\"\n"),
        "{}",
        module.text()
    );
}

#[test]
fn str_values_join_and_compare_and_take_only_str_operands() {
    let mut builder = FunctionBuilder::new("f", Ty::Bool);
    let left = builder.const_str("ab");
    let right = builder.const_str("c");
    let joined = builder.str_concat(left, right);
    let less = builder.str_compare(Comparison::Lt, joined, right);
    let number = builder.const_int(1.into());
    builder.str_concat(number, right);
    builder.str_compare(Comparison::Eq, left, number);
    builder.str_len(joined);
    builder.str_len(number);
    builder.str_repr(joined);
    builder.str_repr(number);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(Some(less))));
    assert!(
        module.text().contains(
            "  %2 = str.concat %0, %1\n  %3 = str.lt %2, %1\n  %4 = const.int 1\n  \
             %5 = str.concat %4, %1\n  %6 = str.eq %0, %4\n  %7 = str.len %2\n  \
             %8 = str.len %4\n  %9 = str.repr %2\n"
        ),
        "{}",
        module.text()
    );
    assert_eq!(
        verify(&module),
        [
            "function @f, block b0, instruction 5: str.concat takes Str for %4, and %4 is Int",
            "function @f, block b0, instruction 6: str.eq takes Str for %4, and %4 is Int",
            "function @f, block b0, instruction 8: str.len takes Str for %4, and %4 is Int",
            "function @f, block b0, instruction 10: str.repr takes Str for %4, and %4 is Int",
        ]
    );
}

#[test]
fn str_operations_of_a_str_and_an_int_give_their_ok_block_their_result() {
    for (operation, name, result) in [
        (RaisingOperation::StrRepeat, "str.repeat", Ty::Str),
        (RaisingOperation::StrGetitem, "str.getitem", Ty::Str),
        (RaisingOperation::StrToInt, "str.to_int", Ty::Int),
    ] {
        let mut builder = FunctionBuilder::new("f", result.clone());
        let text = builder.const_str("ab");
        let count = builder.const_int(3.into());
        let (done, results) = builder.add_block(std::slice::from_ref(&result));
        let (raised, _) = builder.add_block(&[]);
        builder.terminate(raising(operation, (text, count), done, raised));
        builder.switch_to(raised);
        builder.terminate(Terminator::Propagate);
        builder.switch_to(done);
        let mut module = Module::new();
        module.add_function(builder.finish(Terminator::Return(Some(results[0]))));
        assert_eq!(verify(&module), Vec::<String>::new());
        assert!(
            module.text().contains(&format!(
                "  {name} %0, %1 line 2, ok b1(), error b2()\nb1(%2: {result:?}):\n"
            )),
            "{}",
            module.text()
        );
    }
}

#[test]
fn ord_chr_and_write_take_one_operand_and_write_gives_its_ok_block_nothing() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let text = builder.const_str("a");
    let (counted, code) = builder.add_block(&[Ty::Int]);
    let (raised, _) = builder.add_block(&[]);
    let one = |operation, operand, ok| Terminator::Raising {
        operation,
        operands: vec![operand],
        line: 1,
        ok: Successor::new(ok, Vec::new()),
        error: Successor::new(raised, Vec::new()),
    };
    builder.terminate(one(RaisingOperation::StrOrd, text, counted));
    builder.switch_to(counted);
    let (named, character) = builder.add_block(&[Ty::Str]);
    builder.terminate(one(RaisingOperation::StrChr, code[0], named));
    builder.switch_to(named);
    let (written, _) = builder.add_block(&[]);
    builder.terminate(one(RaisingOperation::StrWrite, character[0], written));
    builder.switch_to(raised);
    builder.terminate(Terminator::Propagate);
    builder.switch_to(written);
    let mut module = Module::new();
    module.add_function(builder.finish(Terminator::Return(None)));
    assert_eq!(verify(&module), Vec::<String>::new());
    for part in [
        "  str.ord %0 line 1, ok b1(), error b2()\nb1(%1: Int):\n",
        "  str.chr %1 line 1, ok b3(), error b2()\n",
        "  str.write %2 line 1, ok b4(), error b2()\n",
    ] {
        assert!(module.text().contains(part), "{part}{}", module.text());
    }
}
