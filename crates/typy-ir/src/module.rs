//! A module of TyIR: its functions, each with its parameters, its blocks and the type of
//! each of its values.

use crate::instructions::{Instruction, Terminator};
use crate::types::{Ty, Value};

/// A module of TyIR: the path of its source, which each line of a traceback names, its
/// globals and its functions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Module {
    pub(crate) source: String,
    pub(crate) globals: Vec<Global>,
    pub(crate) functions: Vec<Function>,
}

impl Module {
    /// Returns a module without functions, of no source.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the path of the module's source, as a traceback writes it.
    pub fn set_source(&mut self, path: impl Into<String>) {
        self.source = path.into();
    }

    /// Returns the path of the module's source, empty when none was set.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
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

    /// Adds the global `name`, a module variable that holds a value of type `ty`.
    pub fn add_global(&mut self, name: impl Into<String>, ty: Ty) {
        self.globals.push(Global {
            name: name.into(),
            ty,
        });
    }

    /// Returns the module's globals, in the order they were added.
    #[must_use]
    pub fn globals(&self) -> &[Global] {
        &self.globals
    }

    /// Returns the function `name`, if the module has it.
    #[must_use]
    pub fn function(&self, name: &str) -> Option<&Function> {
        self.functions.iter().find(|function| function.name == name)
    }

    /// Returns the global `name`, if the module has it.
    #[must_use]
    pub fn global(&self, name: &str) -> Option<&Global> {
        self.globals.iter().find(|global| global.name == name)
    }
}

/// A global of a module: a module variable, which is set or not, and the type of the
/// value it holds when set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Global {
    pub(crate) name: String,
    pub(crate) ty: Ty,
}

impl Global {
    /// Returns the global's name in the program, such as `total`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the type of the value it holds.
    #[must_use]
    pub const fn ty(&self) -> &Ty {
        &self.ty
    }
}

/// A function of TyIR, which a `FunctionBuilder` makes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    pub(crate) name: String,
    pub(crate) parameters: Vec<Value>,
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

    /// Returns the function's parameters, values defined when it is called.
    #[must_use]
    pub fn parameters(&self) -> &[Value] {
        &self.parameters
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

/// A block of a function: its parameters, which take the place of phi nodes, its
/// instructions and the terminator that ends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub(crate) parameters: Vec<Value>,
    pub(crate) instructions: Vec<Instruction>,
    pub(crate) terminator: Terminator,
}

impl Block {
    /// Returns the block's parameters, values each jump to it gives; the entry block has
    /// none.
    #[must_use]
    pub fn parameters(&self) -> &[Value] {
        &self.parameters
    }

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
