//! What the first pass records of one block, CPython's `_symtable_entry`, which the
//! passes after it read and complete.

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::ops::{Index, IndexMut};

use typy_lexer::Span;

use super::{Flags, Scope, TableKind};

/// The kind of comprehension a block is, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Comprehension {
    List,
    Set,
    Dict,
    Generator,
}

/// The identity of a node of the tree, its address, by which a pass after the first finds
/// the block the first made for it, as CPython's `_PySymtable_Lookup` finds an entry by
/// its node. The tree outlives the passes, so no address is reused while they run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct NodeKey(usize);

impl NodeKey {
    /// Returns the identity of `node`.
    pub(crate) fn of<T>(node: &T) -> Self {
        Self(std::ptr::from_ref(node).addr())
    }
}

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

/// The facts of one block: its kind and name, where it starts, whether it is nested, its
/// names with their flags in the order first seen, its parameters, its children, its
/// directives, the state of the walk inside it, and the scopes the analysis decides.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a fact of its own, as CPython keeps each in a bit field of _symtable_entry"
)]
pub(crate) struct Block {
    pub(crate) kind: TableKind,
    pub(crate) name: String,
    /// The offset CPython takes the block's line from; `None` for the module.
    pub(crate) start: Option<u32>,
    /// Whether the block is inside a function-like block, or inside a nested one.
    pub(crate) nested: bool,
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
    /// The comprehension the block is, if any.
    pub(crate) comprehension: Option<Comprehension>,
    /// Whether the block holds `yield`, or is a generator expression.
    pub(crate) generator: bool,
    /// Whether the block is an `async def`, or awaits.
    pub(crate) coroutine: bool,
    /// Whether the block sees the names of a class around it: an annotation, type
    /// parameter, type alias or type variable block of a class.
    pub(crate) can_see_class_scope: bool,
    /// Whether the walk is in a statement that may not run: `if`, a loop, `try`, `with`
    /// or `match`, CPython's `ste_in_conditional_block`.
    pub(crate) in_conditional: bool,
    /// Whether the walk is in a `try` statement of the block, CPython's
    /// `ste_in_try_block`.
    pub(crate) in_try: bool,
    /// Whether the walk is in an annotation CPython never evaluates, a variable's in a
    /// function, whose names it does not record.
    pub(crate) in_unevaluated_annotation: bool,
    /// Whether the block has an annotated assignment that may not run.
    pub(crate) has_conditional_annotations: bool,
    /// The annotation block of the block's annotated assignments, once it has one,
    /// CPython's `ste_annotation_block`.
    pub(crate) annotation_scope: Option<BlockId>,
    /// What a type variable block evaluates, which an error message names, such as `a
    /// TypeVar bound`.
    pub(crate) scope_info: Option<&'static str>,
    /// The scope of each name, once the second pass has decided it.
    pub(crate) scopes: HashMap<String, Scope>,
    /// Whether the second pass inlined the comprehension into the block around it,
    /// CPython's `ste_comp_inlined`.
    pub(crate) inlined: bool,
}

impl Block {
    /// Returns a block with no names, no parameters and no children.
    pub(crate) fn new(kind: TableKind, name: String, start: Option<u32>) -> Self {
        Self {
            kind,
            name,
            start,
            nested: false,
            symbols: Vec::new(),
            positions: HashMap::new(),
            parameters: Vec::new(),
            children: Vec::new(),
            directives: Vec::new(),
            mangled_names: None,
            comp_iter_target: false,
            comp_iter_expr: 0,
            comprehension: None,
            generator: false,
            coroutine: false,
            can_see_class_scope: false,
            in_conditional: false,
            in_try: false,
            in_unevaluated_annotation: false,
            has_conditional_annotations: false,
            annotation_scope: None,
            scope_info: None,
            scopes: HashMap::new(),
            inlined: false,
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

    /// Returns the names with their flags, in the order each was first recorded, to
    /// change the flags.
    pub(crate) fn symbols_mut(&mut self) -> impl Iterator<Item = (&str, &mut Flags)> {
        self.symbols
            .iter_mut()
            .map(|(name, flags)| (name.as_str(), flags))
    }
}

/// The blocks of a module, each reached by its `BlockId`, and the block of each function,
/// lambda and comprehension, reached by its node.
#[derive(Debug, Clone, Default)]
pub(crate) struct Blocks {
    blocks: Vec<Block>,
    nodes: HashMap<NodeKey, BlockId>,
}

impl Blocks {
    /// Adds a block and returns its place.
    pub(crate) fn push(&mut self, block: Block) -> BlockId {
        self.blocks.push(block);
        BlockId(self.blocks.len() - 1)
    }

    /// Records that the block `id` is the block of the node `key`.
    pub(crate) fn bind(&mut self, key: NodeKey, id: BlockId) {
        self.nodes.insert(key, id);
    }

    /// Returns the block of the node `key`, which the first pass bound: a function, a
    /// lambda or a comprehension.
    pub(crate) fn of_node(&self, key: NodeKey) -> &Block {
        &self[self.nodes[&key]]
    }
}

impl Index<BlockId> for Blocks {
    type Output = Block;

    fn index(&self, id: BlockId) -> &Block {
        &self.blocks[id.0]
    }
}

impl IndexMut<BlockId> for Blocks {
    fn index_mut(&mut self, id: BlockId) -> &mut Block {
        &mut self.blocks[id.0]
    }
}
