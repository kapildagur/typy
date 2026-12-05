//! The functions of the program: each TyIR function as an internal LLVM function named
//! `typy.` and its name, which returns its result in registers.

use inkwell::module::Linkage;
use typy_ir::Function;

use crate::generator::Generator;
use crate::instructions;

/// Generates `function`.
pub(crate) fn define(generator: &mut Generator<'_>, function: &Function) {
    let returns = generator.types.value(function.returns());
    let ty = generator.types.function(&[], returns);
    let name = format!("typy.{}", function.name());
    let llvm = generator.add_function(&name, ty, Some(Linkage::Internal));
    generator.start(llvm);
    for block in function.blocks() {
        for instruction in block.instructions() {
            instructions::instruction(generator, function, instruction);
        }
        instructions::terminator(generator, block.terminator());
    }
}
