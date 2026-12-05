//! Tests of the crate: the public API is exactly the names the design documents; the
//! builder, the verifier and the text form, through the public API.

use crate::builder::FunctionBuilder;
use crate::instructions::{Instruction, RuntimeFunction, Terminator};
use crate::module::Module;
use crate::types::Ty;
use crate::verify::verify;

/// The names the crate root exports, which section 3 of TyIR's design documents.
const PUBLIC_NAMES: [&str; 5] = [
    "builder::FunctionBuilder",
    "instructions::{Instruction, RuntimeFunction, Terminator}",
    "module::{Block, Function, Module}",
    "types::{Ty, Value}",
    "verify::verify",
];

/// Returns the names `lib.rs` makes public.
fn exported_names() -> Vec<String> {
    let mut names: Vec<String> = include_str!("lib.rs")
        .lines()
        .filter_map(|line| line.strip_prefix("pub use "))
        .map(|name| name.trim_end_matches(';').to_owned())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn the_public_api_is_the_documented_list_of_names() {
    let mut documented: Vec<String> = PUBLIC_NAMES.iter().map(|&name| name.to_owned()).collect();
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
    let sum = main.int_add(one, two);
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
fn an_operand_of_another_type_is_reported_with_its_place() {
    let mut builder = FunctionBuilder::new("f", Ty::None);
    let text = builder.const_str("x");
    let number = builder.const_int(1.into());
    builder.int_add(number, text);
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
