//! A module of TyIR: its functions, each with its parameters, its blocks and the type of
//! each of its values.

use crate::instructions::{Instruction, Terminator};
use crate::types::{Ty, Value};

/// A module of TyIR.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Module {
    pub(crate) functions: Vec<Function>,
}

impl Module {
    /// Returns a module without functions.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `function` to the module.
    pub fn add_function(&mut self, function: Function) {
        self.functions.push(function);
    }

    /// Returns the module's functions, in the order they were added.
    #[must_use]
    pub fn functions(&self) -> &[Function] {
        &self.functions
    }
}

/// A function of TyIR, which a `FunctionBuilder` makes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub(crate) name: String,
    pub(crate) returns: Ty,
    pub(crate) values: Vec<Ty>,
    pub(crate) blocks: Vec<Block>,
}

impl Function {
    /// Returns the function's name in the program, such as `__main__`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the type the function returns.
    #[must_use]
    pub const fn returns(&self) -> &Ty {
        &self.returns
    }

    /// Returns the type of `value`, a value of this function.
    #[must_use]
    pub fn ty(&self, value: Value) -> &Ty {
        &self.values[value.0 as usize]
    }

    /// Returns the function's blocks; the first is its entry.
    #[must_use]
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }
}

/// A block of a function: its instructions and the terminator that ends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub(crate) instructions: Vec<Instruction>,
    pub(crate) terminator: Terminator,
}

impl Block {
    /// Returns the block's instructions, in order.
    #[must_use]
    pub fn instructions(&self) -> &[Instruction] {
        &self.instructions
    }

    /// Returns what ends the block.
    #[must_use]
    pub const fn terminator(&self) -> &Terminator {
        &self.terminator
    }
}
