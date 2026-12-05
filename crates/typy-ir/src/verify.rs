//! The verifier of TyIR, which the driver runs on every module before code generation:
//! each value defined before it is used, each operand of the type its operation takes,
//! and each return of the function's type. A rule broken is an internal error.

use crate::instructions::{Instruction, Terminator};
use crate::module::{Function, Module};
use crate::types::{Ty, Value};

/// Returns a line for each rule `module` breaks, naming the function, the block and the
/// instruction, or none.
#[must_use]
pub fn verify(module: &Module) -> Vec<String> {
    let mut found = Vec::new();
    for function in &module.functions {
        for (index, block) in function.blocks.iter().enumerate() {
            let mut checker = Checker {
                function,
                defined: vec![false; function.values.len()],
                found: &mut found,
                place: String::new(),
            };
            for (position, instruction) in block.instructions.iter().enumerate() {
                checker.place = format!(
                    "function @{}, block b{index}, instruction {position}",
                    function.name
                );
                checker.instruction(instruction);
            }
            checker.place = format!("function @{}, block b{index}, terminator", function.name);
            checker.terminator(&block.terminator);
        }
    }
    found
}

/// The values a block has defined so far, and where the walk stands.
struct Checker<'walk> {
    function: &'walk Function,
    defined: Vec<bool>,
    found: &'walk mut Vec<String>,
    place: String,
}

impl Checker<'_> {
    fn instruction(&mut self, instruction: &Instruction) {
        match instruction {
            Instruction::ConstInt { result, .. } | Instruction::ConstStr { result, .. } => {
                self.define(*result);
            }
            Instruction::IntAdd {
                result,
                left,
                right,
            } => {
                self.operand("int.add", *left, &Ty::Int);
                self.operand("int.add", *right, &Ty::Int);
                self.define(*result);
            }
            Instruction::StrFromInt { result, value } => {
                self.operand("str.from_int", *value, &Ty::Int);
                self.define(*result);
            }
            Instruction::CallRuntime {
                function,
                arguments,
            } => {
                let parameters = function.parameters();
                if arguments.len() != parameters.len() {
                    self.report(format!(
                        "@{} takes {} arguments, and is given {}",
                        function.name(),
                        parameters.len(),
                        arguments.len()
                    ));
                }
                for (&argument, ty) in arguments.iter().zip(parameters) {
                    self.operand(function.name(), argument, ty);
                }
            }
            Instruction::Release { value } => {
                self.used(*value);
            }
        }
    }

    fn terminator(&mut self, terminator: &Terminator) {
        match terminator {
            Terminator::Return(Some(value)) => {
                self.operand("return", *value, self.function.returns());
            }
            Terminator::Return(None) if *self.function.returns() != Ty::None => {
                let returns = self.function.returns().clone();
                self.report(format!(
                    "return gives no value, and the function returns {returns}"
                ));
            }
            Terminator::Return(None) => {}
        }
    }

    /// Marks `value` defined.
    fn define(&mut self, value: Value) {
        self.defined[value.0 as usize] = true;
    }

    /// Checks that `value` is defined before this use, and that its type is `ty`.
    fn operand(&mut self, operation: &str, value: Value, ty: &Ty) {
        if self.used(value) && self.function.ty(value) != ty {
            let actual = self.function.ty(value).clone();
            self.report(format!(
                "{operation} takes {ty} for {value}, and {value} is {actual}"
            ));
        }
    }

    /// Checks that `value` is defined before this use, and returns whether it is.
    fn used(&mut self, value: Value) -> bool {
        let defined = self.defined.get(value.0 as usize).copied().unwrap_or(false);
        if !defined {
            self.report(format!("{value} is used before it is defined"));
        }
        defined
    }

    fn report(&mut self, rule: impl std::fmt::Display) {
        self.found.push(format!("{}: {rule}", self.place));
    }
}
