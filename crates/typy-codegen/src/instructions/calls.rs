//! `call.runtime`: a call of a function of the runtime for its effect.

use typy_ir::{RuntimeFunction, Value};

use crate::generator::Generator;
use crate::runtime;

/// Generates `call.runtime function(arguments)`.
pub(super) fn runtime(generator: &Generator<'_>, function: RuntimeFunction, arguments: &[Value]) {
    let arguments: Vec<_> = arguments
        .iter()
        .map(|&argument| generator.value(argument))
        .collect();
    generator.call(&runtime::called(function), &arguments);
}
