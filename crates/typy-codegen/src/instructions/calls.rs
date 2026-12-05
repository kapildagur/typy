//! `call` and `call.runtime`: a call of a function of the program, with its arguments
//! as values, or of the runtime for its effect.

use inkwell::values::BasicMetadataValueEnum;
use typy_ir::{RuntimeFunction, Value};

use crate::generator::{BUILT, Generator};
use crate::runtime;

/// Generates `call @function(arguments)`, keeping its result as `result`.
pub(super) fn function(
    generator: &mut Generator<'_>,
    result: Option<Value>,
    function: &str,
    arguments: &[Value],
) {
    let callee = generator
        .module
        .get_function(&format!("typy.{function}"))
        .expect("TyIR's verifier checks the module has the function");
    let arguments: Vec<BasicMetadataValueEnum<'_>> = arguments
        .iter()
        .map(|&argument| generator.value(argument).into())
        .collect();
    let call = generator
        .builder
        .build_call(callee, &arguments, "")
        .expect(BUILT);
    if let Some(result) = result {
        let value = call
            .try_as_basic_value()
            .expect_basic("a function that returns a value");
        generator.define(result, value);
    }
}

/// Generates `call.runtime function(arguments)`.
pub(super) fn runtime(generator: &Generator<'_>, function: RuntimeFunction, arguments: &[Value]) {
    let arguments: Vec<_> = arguments
        .iter()
        .map(|&argument| generator.value(argument))
        .collect();
    generator.call(&runtime::called(function), &arguments);
}
