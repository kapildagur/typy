//! The tables of a module: one for each block, in a tree whose root is the module's.

#[cfg(test)]
mod tests;

use super::{BlockId, Blocks, Symbol, TableKind};

/// The table of one block: its kind, its name, where it starts, its parameters, the names
/// it holds and the tables of the blocks inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    kind: TableKind,
    name: String,
    start: Option<u32>,
    nested: bool,
    parameters: Vec<String>,
    symbols: Vec<Symbol>,
    children: Vec<Self>,
}

impl Table {
    /// Returns a table whose symbols are taken in any order and kept sorted by name.
    pub(crate) fn new(
        kind: TableKind,
        name: String,
        start: Option<u32>,
        nested: bool,
        parameters: Vec<String>,
        mut symbols: Vec<Symbol>,
        children: Vec<Self>,
    ) -> Self {
        symbols.sort_unstable_by(|left, right| left.name().cmp(right.name()));
        Self {
            kind,
            name,
            start,
            nested,
            parameters,
            symbols,
            children,
        }
    }

    /// Returns the table of the analysed block `id` and the tables inside it.
    fn from_block(blocks: &Blocks, id: BlockId) -> Self {
        let block = &blocks[id];
        let symbols = block
            .symbols()
            .iter()
            .map(|(name, flags)| Symbol::new(name.clone(), *flags, block.scopes[name]))
            .collect();
        let children = block
            .children
            .iter()
            .map(|&child| Self::from_block(blocks, child))
            .collect();
        Self::new(
            block.kind,
            block.name.clone(),
            block.start,
            block.nested,
            block.parameters.clone(),
            symbols,
            children,
        )
    }

    /// Returns the kind of block the table is of.
    #[must_use]
    pub const fn kind(&self) -> TableKind {
        self.kind
    }

    /// Returns the table's name, CPython's: `top` for the module, the name of a function,
    /// a class or a type alias, `<lambda>`, `<listcomp>`, `<genexpr>` or `__annotate__`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the offset of the source CPython takes the table's line from, such as the
    /// `def` of a function; `None` for the module, which CPython gives no line.
    #[must_use]
    pub const fn start(&self) -> Option<u32> {
        self.start
    }

    /// Returns whether the block is nested: inside a function-like block, or inside a
    /// nested one.
    #[must_use]
    pub const fn is_nested(&self) -> bool {
        self.nested
    }

    /// Returns the names of the block's parameters, in their order, the implicit ones,
    /// such as `.0`, included.
    #[must_use]
    pub fn parameters(&self) -> &[String] {
        &self.parameters
    }

    /// Returns the names the table holds, sorted by name, as CPython's order of some of
    /// them changes from one run to the next.
    #[must_use]
    pub fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    /// Returns the symbol of `name`, mangled as the table holds it, if the table holds it.
    #[must_use]
    pub fn symbol(&self, name: &str) -> Option<&Symbol> {
        self.symbols
            .binary_search_by(|symbol| symbol.name().cmp(name))
            .ok()
            .map(|index| &self.symbols[index])
    }

    /// Returns the tables of the blocks inside this one, in the order CPython enters them,
    /// with the tables inside an inlined comprehension in its place.
    #[must_use]
    pub fn children(&self) -> &[Self] {
        &self.children
    }
}

/// The tables of a module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolTable {
    module: Table,
}

impl SymbolTable {
    pub(crate) const fn new(module: Table) -> Self {
        Self { module }
    }

    /// Returns the tables of the analysed blocks, from the module's block `module` down.
    pub(crate) fn from_blocks(blocks: &Blocks, module: BlockId) -> Self {
        Self::new(Table::from_block(blocks, module))
    }

    /// Returns the module's table, the root of the tree.
    #[must_use]
    pub const fn module(&self) -> &Table {
        &self.module
    }

    /// Returns every table, each before the tables inside it, children in order.
    pub fn tables(&self) -> impl Iterator<Item = &Table> {
        let mut pending = vec![&self.module];
        std::iter::from_fn(move || {
            let table = pending.pop()?;
            pending.extend(table.children().iter().rev());
            Some(table)
        })
    }
}
