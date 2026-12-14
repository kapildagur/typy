//! The LLVM IR of each TyIR instruction and terminator, one module for each family of
//! TyIR's design, section 5, and `raising` for the terminators that end a function or
//! may raise.

mod booleans;
mod calls;
mod constants;
mod division;
mod floats;
pub(crate) mod flow;
mod globals;
mod integers;
pub(crate) mod ownership;
pub(crate) mod raising;
mod strings;
#[cfg(test)]
mod tests;
pub(crate) mod unions;

use typy_ir::{Function, Instruction};

use crate::generator::Generator;
use crate::instructions::ownership::Change;

/// Generates `instruction` of `function`.
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each instruction of TyIR, which grows with the instructions"
)]
pub(crate) fn instruction(
    generator: &mut Generator<'_>,
    function: &Function,
    instruction: &Instruction,
) {
    match instruction {
        Instruction::ConstInt { result, value } => constants::int(generator, *result, value),
        Instruction::ConstStr { result, text } => constants::str(generator, *result, text),
        Instruction::ConstBool { result, value } => constants::bool(generator, *result, *value),
        Instruction::ConstFloat { result, bits } => floats::constant(generator, *result, *bits),
        Instruction::FloatBinary {
            operation,
            result,
            left,
            right,
        } => floats::binary(generator, *operation, *result, (*left, *right)),
        Instruction::FloatCompare {
            comparison,
            result,
            left,
            right,
        } => floats::compare(generator, *comparison, *result, (*left, *right)),
        Instruction::FloatIntCompare {
            comparison,
            result,
            left,
            right,
        } => floats::compare_int(generator, *comparison, *result, (*left, *right)),
        Instruction::FloatUnary {
            operation,
            result,
            operand,
        } => floats::unary(generator, *operation, *result, *operand),
        Instruction::StrFromFloat { result, value } => {
            floats::text(generator, *result, *value);
        }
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
        Instruction::Identical {
            result,
            left,
            right,
        } => booleans::identical(generator, *result, (*left, *right)),
        Instruction::IntFromBool { result, operand } => {
            integers::from_bool(generator, *result, *operand);
        }
        Instruction::IntTruth { result, operand } => {
            integers::truth(generator, *result, *operand);
        }
        Instruction::BoolNot { result, operand } => {
            booleans::not(generator, *result, *operand);
        }
        Instruction::StrLen { result, operand } => strings::len(generator, *result, *operand),
        Instruction::StrRepr { result, operand } => strings::repr(generator, *result, *operand),
        Instruction::StrConcat {
            result,
            left,
            right,
        } => strings::concat(generator, *result, *left, *right),
        Instruction::StrCompare {
            comparison,
            result,
            left,
            right,
        } => strings::compare(generator, *comparison, *result, (*left, *right)),
        #[allow(
            deprecated,
            reason = "the deprecated instruction keeps working until 0.6"
        )]
        Instruction::StrFromInt { result, value } => {
            strings::from_int(generator, *result, *value);
        }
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
        Instruction::UnionWrap { result, value, ty } => {
            unions::wrap(generator, function, (*result, *value), ty);
        }
    }
}
