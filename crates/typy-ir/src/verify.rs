//! The verifier of TyIR, which the driver runs on every module before code generation:
//! each global named once and of a type that takes storage, each value defined before
//! it is used on every path to the use, each operand of the type its operation takes,
//! each global an instruction names in the module, each return of the function's type,
//! and each jump and branch to a block other than the entry, with an argument of each
//! of its parameters' types. A rule broken is an internal error.

mod dominance;

use crate::instructions::{Instruction, Successor, Terminator};
use crate::module::{Function, Module};
use crate::types::{Ty, Value};

use dominance::{dominators, immediate_dominator};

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
            Instruction::IntTruth { result, operand } => {
                self.operand("int.truth", *operand, &Ty::Int);
                self.define(*result);
            }
            Instruction::BoolNot { result, operand } => {
                self.operand("bool.not", *operand, &Ty::Bool);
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
            // Every function may raise, as each may run out of stack (FUN-02).
            Terminator::Return(None) | Terminator::Propagate => {}
            Terminator::Jump(successor) => self.successor("jump", successor),
            Terminator::Branch {
                condition,
                then,
                otherwise,
            } => {
                self.operand("branch", *condition, &Ty::Bool);
                if then.block == otherwise.block {
                    // LLVM's phi takes one value from each block that goes to it.
                    self.report(format!("branch goes to {} both ways", then.block));
                }
                self.successor("branch", then);
                self.successor("branch", otherwise);
            }
            Terminator::Call {
                function,
                arguments,
                ok,
                error,
                ..
            } => {
                let result = self.call(function, arguments);
                self.successor_given("call", ok, result.as_slice());
                self.successor("call", error);
            }
            Terminator::Raise { error, .. } => self.successor("raise", error),
            Terminator::Raising {
                operation,
                left,
                right,
                ok,
                error,
                ..
            } => {
                let name = operation.name();
                let [left_type, right_type] = operation.operands();
                self.operand(name, *left, &left_type);
                self.operand(name, *right, &right_type);
                self.successor_given(name, ok, &[operation.result()]);
                self.successor(name, error);
            }
        }
    }

    /// Checks that `terminator` goes to a block of the function other than its entry,
    /// with one argument of each of its parameters' types.
    fn successor(&mut self, terminator: &str, successor: &Successor) {
        self.successor_given(terminator, successor, &[]);
    }

    /// Checks that `terminator` goes to a block of the function other than its entry,
    /// whose first parameters take values of the types `given`, which the terminator
    /// gives, and each other one argument of its type.
    fn successor_given(&mut self, terminator: &str, successor: &Successor, given: &[Ty]) {
        let block = successor.block;
        let Some(target) = self.function.blocks.get(block.0 as usize) else {
            self.report(format!(
                "{terminator} goes to {block}, which the function lacks"
            ));
            return;
        };
        if block.0 == 0 {
            self.report(format!(
                "{terminator} goes to {block}, the entry, which no block goes to"
            ));
        }
        let parameters = &target.parameters;
        let count = given.len() + successor.arguments.len();
        if count != parameters.len() {
            self.report(format!(
                "{terminator} gives {block} {count} arguments, and it takes {}",
                parameters.len()
            ));
        }
        for (ty, &parameter) in given.iter().zip(parameters) {
            let taken = self.function.ty(parameter);
            if taken != ty {
                let taken = taken.clone();
                self.report(format!(
                    "{terminator} gives {block} {ty} for {parameter}, and {parameter} is {taken}"
                ));
            }
        }
        let rest = parameters.iter().skip(given.len());
        for (&argument, &parameter) in successor.arguments.iter().zip(rest) {
            let ty = self.function.ty(parameter).clone();
            self.operand(terminator, argument, &ty);
        }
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
