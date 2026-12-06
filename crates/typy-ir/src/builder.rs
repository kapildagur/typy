//! The builder of a function, which numbers each value as it adds the instruction that
//! defines it, so a value is defined once.

use typy_lexer::Integer;

use crate::instructions::{
    Instruction, IntBinaryOperation, IntComparison, IntUnaryOperation, RuntimeFunction, Terminator,
};
use crate::module::{Block, Function};
use crate::types::{Ty, Value};

/// A function being built, one instruction after another.
#[derive(Debug, Clone)]
pub struct FunctionBuilder {
    name: String,
    parameters: Vec<Value>,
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
            parameters: Vec::new(),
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

    /// Adds a parameter of type `ty` and returns its value, which the caller lends.
    pub fn parameter(&mut self, ty: Ty) -> Value {
        let value = self.define(ty);
        self.parameters.push(value);
        value
    }

    /// Adds `call @function(arguments)` of a function that returns `returns`, and returns
    /// its result, or none when it returns `None`.
    pub fn call(
        &mut self,
        function: impl Into<String>,
        arguments: Vec<Value>,
        returns: Ty,
    ) -> Option<Value> {
        let result = (returns != Ty::None).then(|| self.define(returns));
        self.instructions.push(Instruction::Call {
            result,
            function: function.into(),
            arguments,
        });
        result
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

    /// Adds `const.bool value` and returns its value.
    pub fn const_bool(&mut self, value: bool) -> Value {
        let result = self.define(Ty::Bool);
        self.instructions
            .push(Instruction::ConstBool { result, value });
        result
    }

    /// Adds `int.OPERATION left, right`, such as `int.add`, and returns its result.
    pub fn int_binary(
        &mut self,
        operation: IntBinaryOperation,
        left: Value,
        right: Value,
    ) -> Value {
        let result = self.define(Ty::Int);
        self.instructions.push(Instruction::IntBinary {
            operation,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `int.OPERATION operand`, such as `int.neg`, and returns its result.
    pub fn int_unary(&mut self, operation: IntUnaryOperation, operand: Value) -> Value {
        let result = self.define(Ty::Int);
        self.instructions.push(Instruction::IntUnary {
            operation,
            result,
            operand,
        });
        result
    }

    /// Adds `int.COMPARISON left, right`, such as `int.lt`, and returns its `bool`.
    pub fn int_compare(&mut self, comparison: IntComparison, left: Value, right: Value) -> Value {
        let result = self.define(Ty::Bool);
        self.instructions.push(Instruction::IntCompare {
            comparison,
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

    /// Adds `str.from_bool value` and returns the `str`.
    pub fn str_from_bool(&mut self, value: Value) -> Value {
        let result = self.define(Ty::Str);
        self.instructions
            .push(Instruction::StrFromBool { result, value });
        result
    }

    /// Adds a call of `function` with `arguments`.
    pub fn call_runtime(&mut self, function: RuntimeFunction, arguments: Vec<Value>) {
        self.instructions.push(Instruction::CallRuntime {
            function,
            arguments,
        });
    }

    /// Adds `retain value`.
    pub fn retain(&mut self, value: Value) {
        self.instructions.push(Instruction::Retain { value });
    }

    /// Adds `release value`.
    pub fn release(&mut self, value: Value) {
        self.instructions.push(Instruction::Release { value });
    }

    /// Adds `global.load @global` of a global of type `ty`, and returns its value.
    pub fn global_load(&mut self, global: impl Into<String>, ty: Ty) -> Value {
        let result = self.define(ty);
        self.instructions.push(Instruction::GlobalLoad {
            result,
            global: global.into(),
        });
        result
    }

    /// Adds `global.store @global, value`.
    pub fn global_store(&mut self, global: impl Into<String>, value: Value) {
        self.instructions.push(Instruction::GlobalStore {
            global: global.into(),
            value,
        });
    }

    /// Adds `global.clear @global`.
    pub fn global_clear(&mut self, global: impl Into<String>) {
        self.instructions.push(Instruction::GlobalClear {
            global: global.into(),
        });
    }

    /// Returns the function, its block ended by `terminator`.
    #[must_use]
    pub fn finish(self, terminator: Terminator) -> Function {
        Function {
            name: self.name,
            parameters: self.parameters,
            returns: self.returns,
            values: self.values,
            blocks: vec![Block {
                instructions: self.instructions,
                terminator,
            }],
        }
    }
}
