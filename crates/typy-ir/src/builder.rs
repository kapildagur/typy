//! The builder of a function, which numbers each value as it adds the instruction that
//! defines it, so a value is defined once.

use typy_lexer::Integer;

use crate::instructions::{Instruction, RuntimeFunction, Terminator};
use crate::module::{Block, Function};
use crate::types::{Ty, Value};

/// A function being built, one instruction after another.
#[derive(Debug, Clone)]
pub struct FunctionBuilder {
    name: String,
    returns: Ty,
    values: Vec<Ty>,
    instructions: Vec<Instruction>,
}

impl FunctionBuilder {
    /// Returns the builder of the function `name`, which returns a value of `returns`.
    #[must_use]
    pub fn new(name: impl Into<String>, returns: Ty) -> Self {
        Self {
            name: name.into(),
            returns,
            values: Vec::new(),
            instructions: Vec::new(),
        }
    }

    /// Returns a new value of type `ty`.
    fn define(&mut self, ty: Ty) -> Value {
        let value = Value(u32::try_from(self.values.len()).expect("fewer than 2^32 values"));
        self.values.push(ty);
        value
    }

    /// Adds `const.int value` and returns its value.
    pub fn const_int(&mut self, value: Integer) -> Value {
        let result = self.define(Ty::Int);
        self.instructions
            .push(Instruction::ConstInt { result, value });
        result
    }

    /// Adds `const.str text` and returns its value.
    pub fn const_str(&mut self, text: impl Into<String>) -> Value {
        let result = self.define(Ty::Str);
        self.instructions.push(Instruction::ConstStr {
            result,
            text: text.into(),
        });
        result
    }

    /// Adds `int.add left, right` and returns the sum.
    pub fn int_add(&mut self, left: Value, right: Value) -> Value {
        let result = self.define(Ty::Int);
        self.instructions.push(Instruction::IntAdd {
            result,
            left,
            right,
        });
        result
    }

    /// Adds `str.from_int value` and returns the `str`.
    pub fn str_from_int(&mut self, value: Value) -> Value {
        let result = self.define(Ty::Str);
        self.instructions
            .push(Instruction::StrFromInt { result, value });
        result
    }

    /// Adds a call of `function` with `arguments`.
    pub fn call_runtime(&mut self, function: RuntimeFunction, arguments: Vec<Value>) {
        self.instructions.push(Instruction::CallRuntime {
            function,
            arguments,
        });
    }

    /// Adds `release value`.
    pub fn release(&mut self, value: Value) {
        self.instructions.push(Instruction::Release { value });
    }

    /// Returns the function, its block ended by `terminator`.
    #[must_use]
    pub fn finish(self, terminator: Terminator) -> Function {
        Function {
            name: self.name,
            returns: self.returns,
            values: self.values,
            blocks: vec![Block {
                instructions: self.instructions,
                terminator,
            }],
        }
    }
}
