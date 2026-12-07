//! The LLVM IR of each TyIR instruction and terminator, one module for each family of
//! TyIR's design, section 5.

mod booleans;
mod calls;
mod constants;
pub(crate) mod flow;
mod globals;
mod integers;
pub(crate) mod ownership;
mod strings;
#[cfg(test)]
mod tests;

use typy_ir::{Function, Instruction};

use crate::generator::Generator;
use crate::instructions::ownership::Change;

/// Generates `instruction` of `function`.
pub(crate) fn instruction(
    generator: &mut Generator<'_>,
    function: &Function,
    instruction: &Instruction,
) {
    match instruction {
        Instruction::ConstInt { result, value } => constants::int(generator, *result, value),
        Instruction::ConstStr { result, text } => constants::str(generator, *result, text),
        Instruction::ConstBool { result, value } => constants::bool(generator, *result, *value),
        Instruction::StrFromBool { result, value } => {
            strings::from_bool(generator, *result, *value);
        }
        Instruction::IntBinary {
            operation,
            result,
            left,
            right,
        } => integers::binary(generator, *operation, *result, *left, *right),
        Instruction::IntUnary {
            operation,
            result,
            operand,
        } => integers::unary(generator, *operation, *result, *operand),
        Instruction::IntCompare {
            comparison,
            result,
            left,
            right,
        } => integers::compare(generator, *comparison, *result, *left, *right),
        Instruction::IntTruth { result, operand } => {
            integers::truth(generator, *result, *operand);
        }
        Instruction::BoolNot { result, operand } => {
            booleans::not(generator, *result, *operand);
        }
        Instruction::StrFromInt { result, value } => {
            strings::from_int(generator, *result, *value);
        }
        Instruction::Call {
            result,
            function: called,
            arguments,
        } => calls::function(generator, *result, called, arguments),
        Instruction::CallRuntime {
            function: called,
            arguments,
        } => calls::runtime(generator, *called, arguments),
        Instruction::Retain { value } => {
            let llvm = generator.value(*value);
            ownership::counted(generator, llvm, function.ty(*value), Change::Retain);
        }
        Instruction::Release { value } => {
            let llvm = generator.value(*value);
            ownership::counted(generator, llvm, function.ty(*value), Change::Release);
        }
        Instruction::GlobalLoad { result, global } => globals::load(generator, *result, global),
        Instruction::GlobalStore { global, value } => globals::store(generator, global, *value),
        Instruction::GlobalClear { global } => globals::clear(generator, global),
    }
}
