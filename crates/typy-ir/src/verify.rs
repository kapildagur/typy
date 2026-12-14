//! The verifier of TyIR, which the driver runs on every module before code generation:
//! each global named once and of a type that takes storage, each value defined before
//! it is used on every path to the use, each operand of the type its operation takes,
//! each global an instruction names in the module, each return of the function's type,
//! and each jump and branch to a block other than the entry, with an argument of each
//! of its parameters' types. A rule broken is an internal error.

mod dominance;
mod terminators;
mod unions;

use crate::instructions::Instruction;
use crate::module::{Function, Module};
use crate::operations::RuntimeFunction;
use crate::types::{Ty, Value};

use dominance::{dominators, immediate_dominator};
use unions::malformed;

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
        if let Some(problem) = malformed(&global.ty) {
            found.push(format!("global @{}: {problem}", global.name));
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
        let types = function.values.iter().chain([&function.returns]);
        for ty in types {
            if let Some(problem) = malformed(ty) {
                found.push(format!("function @{}: {problem}", function.name));
            }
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
        blocks(module, function, &mut found);
    }
    found
}

/// Checks the blocks of `function`, each where the values it may use are known: those
/// its entry gives, and those of every block each path to it goes through.
fn blocks(module: &Module, function: &Function, found: &mut Vec<String>) {
    let dominators = dominators(function);
    let count = function.blocks.len();
    // A block comes after the blocks that dominate it, which have fewer dominators.
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by_key(|&index| {
        dominators[index]
            .iter()
            .filter(|&&dominates| dominates)
            .count()
    });
    let mut defined_at_end: Vec<Vec<bool>> = vec![Vec::new(); count];
    for index in order {
        let block = &function.blocks[index];
        let mut defined = if index == 0 {
            let mut defined = vec![false; function.values.len()];
            for &parameter in &function.parameters {
                defined[parameter.0 as usize] = true;
            }
            defined
        } else {
            match immediate_dominator(&dominators, index) {
                Some(dominator) => defined_at_end[dominator].clone(),
                // No path reaches the block, so it may use any value, as LLVM allows.
                None => vec![true; function.values.len()],
            }
        };
        for &parameter in &block.parameters {
            defined[parameter.0 as usize] = true;
            if *function.ty(parameter) == Ty::None {
                found.push(format!(
                    "function @{}, block b{index}: parameter {parameter} is None, which takes \
                     no storage",
                    function.name
                ));
            }
        }
        let mut checker = Checker {
            module,
            function,
            defined,
            found,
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
        defined_at_end[index] = checker.defined;
    }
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
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each instruction of TyIR, which grows with the instructions"
    )]
    fn instruction(&mut self, instruction: &Instruction) {
        match instruction {
            Instruction::ConstInt { result, .. }
            | Instruction::ConstFloat { result, .. }
            | Instruction::ConstStr { result, .. }
            | Instruction::ConstBool { result, .. } => {
                self.define(*result);
            }
            Instruction::StrFromBool { result, value } => {
                self.unary("str.from_bool", *value, &Ty::Bool, *result);
            }
            Instruction::StrFromFloat { result, value } => {
                self.unary("str.from_float", *value, &Ty::Float, *result);
            }
            Instruction::FloatBinary {
                operation,
                result,
                left,
                right,
            } => {
                let name = format!("float.{}", operation.name());
                self.binary(&name, (*left, *right), &Ty::Float, *result);
            }
            Instruction::FloatCompare {
                comparison,
                result,
                left,
                right,
            } => {
                let name = format!("float.{}", comparison.name());
                self.binary(&name, (*left, *right), &Ty::Float, *result);
            }
            Instruction::FloatIntCompare {
                comparison,
                result,
                left,
                right,
            } => {
                let name = format!("float.{}_int", comparison.name());
                self.operand(&name, *left, &Ty::Float);
                self.operand(&name, *right, &Ty::Int);
                self.define(*result);
            }
            Instruction::FloatUnary {
                operation,
                result,
                operand,
            } => {
                let name = format!("float.{}", operation.name());
                self.unary(&name, *operand, &Ty::Float, *result);
            }
            Instruction::IntBinary {
                operation,
                result,
                left,
                right,
            } => {
                let name = format!("int.{}", operation.name());
                self.binary(&name, (*left, *right), &Ty::Int, *result);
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
                self.binary(&name, (*left, *right), &Ty::Int, *result);
            }
            Instruction::IntFromBool { result, operand } => {
                self.unary("int.from_bool", *operand, &Ty::Bool, *result);
            }
            Instruction::IntTruth { result, operand } => {
                self.unary("int.truth", *operand, &Ty::Int, *result);
            }
            Instruction::BoolNot { result, operand } => {
                self.unary("bool.not", *operand, &Ty::Bool, *result);
            }
            Instruction::StrLen { result, operand } => {
                self.unary("str.len", *operand, &Ty::Str, *result);
            }
            Instruction::StrRepr { result, operand } => {
                self.unary("str.repr", *operand, &Ty::Str, *result);
            }
            Instruction::StrConcat {
                result,
                left,
                right,
            } => self.binary("str.concat", (*left, *right), &Ty::Str, *result),
            Instruction::StrCompare {
                comparison,
                result,
                left,
                right,
            } => {
                let name = format!("str.{}", comparison.name());
                self.binary(&name, (*left, *right), &Ty::Str, *result);
            }
            #[allow(
                deprecated,
                reason = "the deprecated instruction keeps working until 0.6"
            )]
            Instruction::StrFromInt { result, value } => {
                self.unary("str.from_int", *value, &Ty::Int, *result);
            }
            Instruction::CallRuntime {
                function,
                arguments,
            } => self.runtime_call(*function, arguments),
            Instruction::Retain { value } => self.counted("retain", *value),
            Instruction::Release { value } => self.counted("release", *value),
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
            Instruction::UnionWrap { result, value, ty } => self.wrap(*result, *value, ty),
        }
    }

    /// Checks a call of the runtime's `function`: as many `arguments` as it takes, each
    /// of its parameter's type.
    fn runtime_call(&mut self, function: RuntimeFunction, arguments: &[Value]) {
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

    /// Checks an operation on one operand, of type `ty`, which defines `result`.
    fn unary(&mut self, operation: &str, operand: Value, ty: &Ty, result: Value) {
        self.operand(operation, operand, ty);
        self.define(result);
    }

    /// Checks an operation on two operands, each of type `ty`, which defines `result`.
    fn binary(&mut self, operation: &str, (left, right): (Value, Value), ty: &Ty, result: Value) {
        self.operand(operation, left, ty);
        self.operand(operation, right, ty);
        self.define(result);
    }

    /// Marks `value` defined.
    fn define(&mut self, value: Value) {
        self.defined[value.0 as usize] = true;
    }

    /// Checks a call of the function `name` of the module, one argument of each
    /// parameter's type, and returns the type of its result, none when the function
    /// returns `None` or the module lacks it.
    fn call(&mut self, name: &str, arguments: &[Value]) -> Option<Ty> {
        let Some(callee) = self.module.function(name) else {
            self.report(format!("@{name} is no function of the module"));
            return None;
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
        (callee.returns != Ty::None).then(|| callee.returns.clone())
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

    /// Checks that `value`, which `operation`, `retain` or `release`, counts a reference
    /// to, is defined before this use and of a type that may hold one: an `Int`, a `Str`,
    /// or a union with one of them.
    fn counted(&mut self, operation: &str, value: Value) {
        if self.used(value) && !self.function.ty(value).counted() {
            let actual = self.function.ty(value).clone();
            self.report(format!(
                "{operation} takes a type that may hold a reference, and {value} is {actual}"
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
