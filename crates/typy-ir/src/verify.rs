//! The verifier of TyIR, which the driver runs on every module before code generation:
//! each global named once and of a type that takes storage, each value defined before
//! it is used, each operand of the type its operation takes, each global an instruction
//! names in the module, and each return of the function's type. A rule broken is an
//! internal error.

use crate::instructions::{Instruction, Terminator};
use crate::module::{Function, Module};
use crate::types::{Ty, Value};

/// Returns a line for each rule `module` breaks, naming the function, the block and the
/// instruction, or none.
#[must_use]
pub fn verify(module: &Module) -> Vec<String> {
    let mut found = Vec::new();
    for (index, global) in module.globals.iter().enumerate() {
        if module.globals[..index]
            .iter()
            .any(|earlier| earlier.name == global.name)
        {
            found.push(format!(
                "global @{}: the module has another of its name",
                global.name
            ));
        }
        if global.ty == Ty::None {
            found.push(format!("global @{}: None takes no storage", global.name));
        }
    }
    for (index, function) in module.functions.iter().enumerate() {
        if module.functions[..index]
            .iter()
            .any(|earlier| earlier.name == function.name)
        {
            found.push(format!(
                "function @{}: the module has another of its name",
                function.name
            ));
        }
        for &parameter in &function.parameters {
            if *function.ty(parameter) == Ty::None {
                found.push(format!(
                    "function @{}: parameter {parameter} is None, which takes no storage",
                    function.name
                ));
            }
        }
    }
    for function in &module.functions {
        for (index, block) in function.blocks.iter().enumerate() {
            let mut defined = vec![false; function.values.len()];
            for &parameter in &function.parameters {
                defined[parameter.0 as usize] = true;
            }
            let mut checker = Checker {
                module,
                function,
                defined,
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
    module: &'walk Module,
    function: &'walk Function,
    defined: Vec<bool>,
    found: &'walk mut Vec<String>,
    place: String,
}

impl<'walk> Checker<'walk> {
    fn instruction(&mut self, instruction: &Instruction) {
        match instruction {
            Instruction::ConstInt { result, .. }
            | Instruction::ConstStr { result, .. }
            | Instruction::ConstBool { result, .. } => {
                self.define(*result);
            }
            Instruction::StrFromBool { result, value } => {
                self.operand("str.from_bool", *value, &Ty::Bool);
                self.define(*result);
            }
            Instruction::IntBinary {
                operation,
                result,
                left,
                right,
            } => {
                let name = format!("int.{}", operation.name());
                self.operand(&name, *left, &Ty::Int);
                self.operand(&name, *right, &Ty::Int);
                self.define(*result);
            }
            Instruction::IntUnary {
                operation,
                result,
                operand,
            } => {
                self.operand(&format!("int.{}", operation.name()), *operand, &Ty::Int);
                self.define(*result);
            }
            Instruction::IntCompare {
                comparison,
                result,
                left,
                right,
            } => {
                let name = format!("int.{}", comparison.name());
                self.operand(&name, *left, &Ty::Int);
                self.operand(&name, *right, &Ty::Int);
                self.define(*result);
            }
            Instruction::StrFromInt { result, value } => {
                self.operand("str.from_int", *value, &Ty::Int);
                self.define(*result);
            }
            Instruction::Call {
                result,
                function,
                arguments,
            } => self.call(*result, function, arguments),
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
            Instruction::Retain { value } | Instruction::Release { value } => {
                self.used(*value);
            }
            Instruction::GlobalLoad { result, global } => {
                if let Some(ty) = self.global(global) {
                    self.typed("global.load", *result, ty);
                }
                self.define(*result);
            }
            Instruction::GlobalStore { global, value } => {
                if let Some(ty) = self.global(global) {
                    self.operand("global.store", *value, ty);
                }
            }
            Instruction::GlobalClear { global } => {
                self.global(global);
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

    /// Checks a call of the function `name` of the module: one argument of each
    /// parameter's type, and a result exactly when the function returns a value, of its
    /// type.
    fn call(&mut self, result: Option<Value>, name: &str, arguments: &[Value]) {
        let Some(callee) = self.module.function(name) else {
            self.report(format!("@{name} is no function of the module"));
            return;
        };
        if arguments.len() != callee.parameters.len() {
            self.report(format!(
                "@{name} takes {} arguments, and is given {}",
                callee.parameters.len(),
                arguments.len()
            ));
        }
        for (&argument, &parameter) in arguments.iter().zip(&callee.parameters) {
            self.operand(name, argument, callee.ty(parameter));
        }
        match result {
            Some(result) => {
                self.typed(name, result, &callee.returns);
                self.define(result);
            }
            None if callee.returns != Ty::None => {
                let returns = callee.returns.clone();
                self.report(format!(
                    "@{name} returns {returns}, and the call keeps no result"
                ));
            }
            None => {}
        }
    }

    /// Returns the type of the global `name`, or reports that the module has no such
    /// global.
    fn global(&mut self, name: &str) -> Option<&'walk Ty> {
        let ty = self.module.global(name).map(|global| &global.ty);
        if ty.is_none() {
            self.report(format!("@{name} is no global of the module"));
        }
        ty
    }

    /// Checks that `result`, which `operation` defines, has the type `ty`.
    fn typed(&mut self, operation: &str, result: Value, ty: &Ty) {
        let actual = self.function.ty(result);
        if actual != ty {
            let actual = actual.clone();
            self.report(format!(
                "{operation} gives {ty} for {result}, and {result} is {actual}"
            ));
        }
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
