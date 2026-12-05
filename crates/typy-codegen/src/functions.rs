//! The functions of the program: each TyIR function as an internal LLVM function named
//! `typy.` and its name, which takes its parameters and returns its result as values,
//! each in registers. Every function is declared before any is defined, so a call may
//! name one the module defines later.

use inkwell::module::Linkage;
use inkwell::values::FunctionValue;
use typy_ir::Function;

use crate::generator::Generator;
use crate::instructions;

/// Declares `function`.
pub(crate) fn declare(generator: &Generator<'_>, function: &Function) {
    let types = &generator.types;
    let parameters: Vec<_> = function
        .parameters()
        .iter()
        .map(|&parameter| function.ty(parameter).clone())
        .collect();
    let ty = types.values_function(&parameters, types.value(function.returns()));
    generator.add_function(&name(function), ty, Some(Linkage::Internal));
}

/// Generates the body of `function`, which `declare` declared.
pub(crate) fn define(generator: &mut Generator<'_>, function: &Function) {
    let llvm = declared(generator, function);
    generator.start(llvm);
    for (&parameter, value) in function.parameters().iter().zip(llvm.get_param_iter()) {
        generator.define(parameter, value);
    }
    for block in function.blocks() {
        for instruction in block.instructions() {
            instructions::instruction(generator, function, instruction);
        }
        instructions::terminator(generator, block.terminator());
    }
}

/// Returns the LLVM function of `function`, which `declare` declared.
fn declared<'ctx>(generator: &Generator<'ctx>, function: &Function) -> FunctionValue<'ctx> {
    generator
        .module
        .get_function(&name(function))
        .expect("each function is declared before any is defined")
}

/// Returns the LLVM name of `function`: `typy.` and its name.
fn name(function: &Function) -> String {
    format!("typy.{}", function.name())
}
