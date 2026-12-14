//! The checks of the terminators that end a block: each return of the function's type,
//! each jump, branch, call and raising operation to blocks of the function other than
//! its entry, with an argument of each of their parameters' types.

use super::Checker;
use crate::instructions::{Successor, Terminator};
use crate::types::{Ty, Value};

impl Checker<'_> {
    pub(super) fn terminator(&mut self, terminator: &Terminator) {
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
            Terminator::Match { value, arms } => self.arms(*value, arms),
            Terminator::Raising {
                operation,
                operands,
                ok,
                error,
                ..
            } => {
                let name = operation.name();
                let types = operation.operands();
                if operands.len() != types.len() {
                    self.report(format!(
                        "{name} takes {} operands, and is given {}",
                        types.len(),
                        operands.len()
                    ));
                }
                for (&operand, ty) in operands.iter().zip(types) {
                    self.operand(name, operand, ty);
                }
                let result = Some(operation.result()).filter(|ty| *ty != Ty::None);
                self.successor_given(name, ok, result.as_slice());
                self.successor(name, error);
            }
        }
    }

    /// Checks a `match` of the union `value`: one arm for each member, to blocks apart, as
    /// LLVM's phi takes one value from each block, each taking the member's value first,
    /// but for `None`.
    fn arms(&mut self, value: Value, arms: &[Successor]) {
        let ty = self.function.ty(value).clone();
        if !self.used(value) {
            return;
        }
        let Ty::Union(members) = &ty else {
            self.report(format!(
                "match takes a union for {value}, and {value} is {ty}"
            ));
            return;
        };
        if arms.len() != members.len() {
            self.report(format!(
                "match of {ty} takes {} arms, and is given {}",
                members.len(),
                arms.len()
            ));
        }
        for (index, arm) in arms.iter().enumerate() {
            if arms[..index]
                .iter()
                .any(|earlier| earlier.block == arm.block)
            {
                self.report(format!("match goes to {} twice", arm.block));
            }
        }
        for (member, arm) in members.iter().zip(arms) {
            let given = Some(member.clone()).filter(|member| *member != Ty::None);
            self.successor_given("match", arm, given.as_slice());
        }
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
}
