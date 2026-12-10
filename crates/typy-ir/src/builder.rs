//! The builder of a function, which numbers each value as it adds the instruction that
//! defines it, so a value is defined once, and each block as it adds it; instructions go
//! into one block at a time, until a terminator ends it.

use typy_lexer::{Integer, Text};

use crate::instructions::{Instruction, Terminator};
use crate::module::{Block, Function};
use crate::operations::{
    Comparison, FloatBinaryOperation, FloatUnaryOperation, IntBinaryOperation, IntUnaryOperation,
    RuntimeFunction,
};
use crate::types::{BlockId, Ty, Value};

/// A function being built, one instruction after another.
#[derive(Debug, Clone)]
pub struct FunctionBuilder {
    name: String,
    parameters: Vec<Value>,
    returns: Ty,
    values: Vec<Ty>,
    blocks: Vec<Building>,
    current: Option<BlockId>,
}

/// A block being built: its parameters, its instructions, and its terminator once one
/// ends it.
#[derive(Debug, Clone, Default)]
struct Building {
    parameters: Vec<Value>,
    instructions: Vec<Instruction>,
    terminator: Option<Terminator>,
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
            blocks: vec![Building::default()],
            current: Some(BlockId(0)),
        }
    }

    /// Adds `instruction` to the block being built.
    fn push(&mut self, instruction: Instruction) {
        let current = self
            .current
            .expect("an instruction goes into a block no terminator has ended");
        self.blocks[current.index()].instructions.push(instruction);
    }

    /// Adds a block whose parameters are of the types `parameters`, and returns it with
    /// its parameters. Instructions go on into the block being built until `switch_to`.
    ///
    /// # Panics
    ///
    /// Panics when the function has 2^32 blocks already.
    pub fn add_block(&mut self, parameters: &[Ty]) -> (BlockId, Vec<Value>) {
        let block = BlockId(u32::try_from(self.blocks.len()).expect("fewer than 2^32 blocks"));
        let values: Vec<Value> = parameters
            .iter()
            .map(|ty| self.define(ty.clone()))
            .collect();
        self.blocks.push(Building {
            parameters: values.clone(),
            ..Building::default()
        });
        (block, values)
    }

    /// Adds the instructions that follow to `block`, unless a terminator has ended it,
    /// which leaves no block to add them to.
    pub fn switch_to(&mut self, block: BlockId) {
        self.current = self.blocks[block.index()]
            .terminator
            .is_none()
            .then_some(block);
    }

    /// Ends the block being built with `terminator`; the instructions that follow go into
    /// the block `switch_to` names next.
    ///
    /// # Panics
    ///
    /// Panics when no block is being built, as a terminator has ended the last one.
    pub fn terminate(&mut self, terminator: Terminator) {
        let current = self
            .current
            .take()
            .expect("a terminator ends a block no terminator has ended");
        self.blocks[current.index()].terminator = Some(terminator);
    }

    /// Returns the block being built, or none when a terminator has ended it, so what
    /// follows cannot run.
    #[must_use]
    pub const fn current(&self) -> Option<BlockId> {
        self.current
    }

    /// Returns a new value of type `ty`.
    fn define(&mut self, ty: Ty) -> Value {
        let value = Value(u32::try_from(self.values.len()).expect("fewer than 2^32 values"));
        self.values.push(ty);
        value
    }

    /// Returns the type of `value`, a value this builder defined.
    #[must_use]
    pub fn ty(&self, value: Value) -> &Ty {
        &self.values[value.0 as usize]
    }

    /// Adds a parameter of type `ty` and returns its value, which the caller lends.
    pub fn parameter(&mut self, ty: Ty) -> Value {
        let value = self.define(ty);
        self.parameters.push(value);
        value
    }

    /// Adds `const.int value` and returns its value.
    pub fn const_int(&mut self, value: Integer) -> Value {
        let result = self.define(Ty::Int);
        self.push(Instruction::ConstInt { result, value });
        result
    }

    /// Adds `const.str text` and returns its value.
    pub fn const_str(&mut self, text: impl Into<Text>) -> Value {
        let result = self.define(Ty::Str);
        self.push(Instruction::ConstStr {
            result,
            text: text.into(),
        });
        result
    }

    /// Adds `const.bool value` and returns its value.
    pub fn const_bool(&mut self, value: bool) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::ConstBool { result, value });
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
        self.push(Instruction::IntBinary {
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
        self.push(Instruction::IntUnary {
            operation,
            result,
            operand,
        });
        result
    }

    /// Adds `int.COMPARISON left, right`, such as `int.lt`, and returns its `bool`.
    pub fn int_compare(&mut self, comparison: Comparison, left: Value, right: Value) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::IntCompare {
            comparison,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `int.truth operand` and returns its `bool`.
    pub fn int_truth(&mut self, operand: Value) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::IntTruth { result, operand });
        result
    }

    /// Adds `bool.not operand` and returns its `bool`.
    pub fn bool_not(&mut self, operand: Value) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::BoolNot { result, operand });
        result
    }

    /// Adds `const.float value` and returns the `float`.
    pub fn const_float(&mut self, value: f64) -> Value {
        let result = self.define(Ty::Float);
        let bits = value.to_bits();
        self.push(Instruction::ConstFloat { result, bits });
        result
    }

    /// Adds `float.OPERATION left, right` and returns its `float`.
    pub fn float_binary(
        &mut self,
        operation: FloatBinaryOperation,
        left: Value,
        right: Value,
    ) -> Value {
        let result = self.define(Ty::Float);
        self.push(Instruction::FloatBinary {
            operation,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `float.COMPARISON left, right` and returns its `bool`.
    pub fn float_compare(&mut self, comparison: Comparison, left: Value, right: Value) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::FloatCompare {
            comparison,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `float.OPERATION operand` and returns its `float`.
    pub fn float_unary(&mut self, operation: FloatUnaryOperation, operand: Value) -> Value {
        let result = self.define(Ty::Float);
        self.push(Instruction::FloatUnary {
            operation,
            result,
            operand,
        });
        result
    }

    /// Adds `str.from_float value` and returns the `str`.
    pub fn str_from_float(&mut self, value: Value) -> Value {
        let result = self.define(Ty::Str);
        self.push(Instruction::StrFromFloat { result, value });
        result
    }

    /// Adds `str.len operand` and returns its `int`.
    pub fn str_len(&mut self, operand: Value) -> Value {
        let result = self.define(Ty::Int);
        self.push(Instruction::StrLen { result, operand });
        result
    }

    /// Adds `str.repr operand` and returns its `str`.
    pub fn str_repr(&mut self, operand: Value) -> Value {
        let result = self.define(Ty::Str);
        self.push(Instruction::StrRepr { result, operand });
        result
    }

    /// Adds `str.concat left, right` and returns its `str`.
    pub fn str_concat(&mut self, left: Value, right: Value) -> Value {
        let result = self.define(Ty::Str);
        self.push(Instruction::StrConcat {
            result,
            left,
            right,
        });
        result
    }

    /// Adds `str.COMPARISON left, right` and returns its `Bool`.
    pub fn str_compare(&mut self, comparison: Comparison, left: Value, right: Value) -> Value {
        let result = self.define(Ty::Bool);
        self.push(Instruction::StrCompare {
            comparison,
            result,
            left,
            right,
        });
        result
    }

    /// Adds `str.from_int value` and returns the `str`.
    #[deprecated(
        since = "0.5.0",
        note = "use `RaisingOperation::StrFromInt`, which raises `ValueError` past 4,300 \
                digits as `str()` does"
    )]
    pub fn str_from_int(&mut self, value: Value) -> Value {
        let result = self.define(Ty::Str);
        #[allow(
            deprecated,
            reason = "the deprecated builder adds the deprecated instruction"
        )]
        let instruction = Instruction::StrFromInt { result, value };
        self.push(instruction);
        result
    }

    /// Adds `str.from_bool value` and returns the `str`.
    pub fn str_from_bool(&mut self, value: Value) -> Value {
        let result = self.define(Ty::Str);
        self.push(Instruction::StrFromBool { result, value });
        result
    }

    /// Adds a call of `function` with `arguments`.
    pub fn call_runtime(&mut self, function: RuntimeFunction, arguments: Vec<Value>) {
        self.push(Instruction::CallRuntime {
            function,
            arguments,
        });
    }

    /// Adds `retain value`.
    pub fn retain(&mut self, value: Value) {
        self.push(Instruction::Retain { value });
    }

    /// Adds `release value`.
    pub fn release(&mut self, value: Value) {
        self.push(Instruction::Release { value });
    }

    /// Adds `global.load @global` of a global of type `ty`, and returns its value.
    pub fn global_load(&mut self, global: impl Into<String>, ty: Ty) -> Value {
        let result = self.define(ty);
        self.push(Instruction::GlobalLoad {
            result,
            global: global.into(),
        });
        result
    }

    /// Adds `global.store @global, value`.
    pub fn global_store(&mut self, global: impl Into<String>, value: Value) {
        self.push(Instruction::GlobalStore {
            global: global.into(),
            value,
        });
    }

    /// Adds `global.clear @global`.
    pub fn global_clear(&mut self, global: impl Into<String>) {
        self.push(Instruction::GlobalClear {
            global: global.into(),
        });
    }

    /// Returns the function, the block being built ended by `terminator`, and every other
    /// block ended before.
    ///
    /// # Panics
    ///
    /// Panics when no block is being built, or when a block was never ended.
    #[must_use]
    pub fn finish(mut self, terminator: Terminator) -> Function {
        self.terminate(terminator);
        self.build()
    }

    /// Returns the function, each of whose blocks a terminator has ended, as when every
    /// path of its body returns.
    ///
    /// # Panics
    ///
    /// Panics when a block was never ended.
    #[must_use]
    pub fn build(self) -> Function {
        let blocks = self
            .blocks
            .into_iter()
            .map(|block| Block {
                parameters: block.parameters,
                instructions: block.instructions,
                terminator: block.terminator.expect("a terminator ends each block"),
            })
            .collect();
        Function {
            name: self.name,
            parameters: self.parameters,
            returns: self.returns,
            values: self.values,
            blocks,
        }
    }
}
