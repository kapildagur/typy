//! The LLVM IR of each TyIR instruction and terminator, one module for each family of
//! TyIR's design, section 5.

mod calls;
mod constants;
mod integers;
mod ownership;
mod strings;
#[cfg(test)]
mod tests;

use typy_ir::{Function, Instruction, Terminator};

use crate::generator::{BUILT, Generator};

/// Generates `instruction` of `function`.
pub(crate) fn instruction(
    generator: &mut Generator<'_>,
    function: &Function,
    instruction: &Instruction,
) {
    match instruction {
        Instruction::ConstInt { result, value } => constants::int(generator, *result, value),
        Instruction::ConstStr { result, text } => constants::str(generator, *result, text),
        Instruction::IntAdd {
            result,
            left,
            right,
        } => integers::add(generator, *result, *left, *right),
        Instruction::StrFromInt { result, value } => {
            strings::from_int(generator, *result, *value);
        }
        Instruction::CallRuntime {
            function: called,
            arguments,
        } => calls::runtime(generator, *called, arguments),
        Instruction::Release { value } => {
            ownership::release(generator, *value, function.ty(*value));
        }
    }
}

/// Generates `terminator`.
pub(crate) fn terminator(generator: &Generator<'_>, terminator: &Terminator) {
    let builder = &generator.builder;
    match terminator {
        Terminator::Return(Some(value)) => {
            builder
                .build_return(Some(&generator.value(*value)))
                .expect(BUILT);
        }
        Terminator::Return(None) => {
            builder.build_return(None).expect(BUILT);
        }
    }
}
