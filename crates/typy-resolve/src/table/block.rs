//! What the first pass records of one block, CPython's `_symtable_entry`, which the
//! passes after it read and complete.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "a block is read only by the tests so far, which the lint does not count"
    )
)]

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::ops::{Index, IndexMut};

use typy_lexer::Span;

use super::{Flags, TableKind};

/// The place of a block among the blocks of a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct BlockId(usize);

/// A `global` or `nonlocal` statement of a block, which CPython records with the name it
/// declares, mangled, and its place, where an error about the name is placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Directive {
    pub(crate) name: String,
    pub(crate) span: Span,
}

/// The facts of one block: its kind and name, where it starts, whether it is nested or a
/// method, its names with their flags in the order first seen, its parameters, its
/// children, its directives, and the state of the walk inside it.
#[derive(Debug, Clone)]
pub(crate) struct Block {
    pub(crate) kind: TableKind,
    pub(crate) name: String,
    /// The offset CPython takes the block's line from; `None` for the module.
    pub(crate) start: Option<u32>,
    /// Whether the block is inside a function-like block, or inside a nested one.
    pub(crate) nested: bool,
    /// Whether the block is a function defined in a class body.
    pub(crate) method: bool,
    symbols: Vec<(String, Flags)>,
    positions: HashMap<String, usize>,
    /// The parameters, implicit ones included, in their order: CPython's `varnames`.
    pub(crate) parameters: Vec<String>,
    pub(crate) children: Vec<BlockId>,
    pub(crate) directives: Vec<Directive>,
    /// In the type parameter block of a generic class, and the blocks inside it but the
    /// class's, the only names mangled: the type parameters.
    pub(crate) mangled_names: Option<HashSet<String>>,
    /// Whether the walk is in the target of a comprehension's `for`.
    pub(crate) comp_iter_target: bool,
    /// How deep the walk is inside the iterable of a comprehension's `for`.
    pub(crate) comp_iter_expr: u32,
}

impl Block {
    /// Returns a block with no names, no parameters and no children.
    pub(crate) fn new(kind: TableKind, name: String, start: Option<u32>) -> Self {
        Self {
            kind,
            name,
            start,
            nested: false,
            method: false,
            symbols: Vec::new(),
            positions: HashMap::new(),
            parameters: Vec::new(),
            children: Vec::new(),
            directives: Vec::new(),
            mangled_names: None,
            comp_iter_target: false,
            comp_iter_expr: 0,
        }
    }

    /// Returns the flags recorded of `name`, as the block holds it, if any.
    pub(crate) fn flags(&self, name: &str) -> Option<Flags> {
        self.positions
            .get(name)
            .map(|&position| self.symbols[position].1)
    }

    /// Sets the flags of `name`, which keeps its place if the block holds it already and
    /// is added after the others if not, as a Python `dict` keeps its keys.
    pub(crate) fn set_flags(&mut self, name: &str, flags: Flags) {
        if let Some(&position) = self.positions.get(name) {
            self.symbols[position].1 = flags;
            return;
        }
        self.positions.insert(name.to_owned(), self.symbols.len());
        self.symbols.push((name.to_owned(), flags));
    }

    /// Returns the names with their flags, in the order each was first recorded.
    pub(crate) fn symbols(&self) -> &[(String, Flags)] {
        &self.symbols
    }
}

/// The blocks of a module, each reached by its `BlockId`.
#[derive(Debug, Clone, Default)]
pub(crate) struct Blocks(Vec<Block>);

impl Blocks {
    /// Adds a block and returns its place.
    pub(crate) fn push(&mut self, block: Block) -> BlockId {
        self.0.push(block);
        BlockId(self.0.len() - 1)
    }
}

impl Index<BlockId> for Blocks {
    type Output = Block;

    fn index(&self, id: BlockId) -> &Block {
        &self.0[id.0]
    }
}

impl IndexMut<BlockId> for Blocks {
    fn index_mut(&mut self, id: BlockId) -> &mut Block {
        &mut self.0[id.0]
    }
}
