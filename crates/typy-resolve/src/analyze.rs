//! The second pass of the symbol table, CPython's `symtable_analyze` (ADR-0030): from the
//! module down, it gives each name of each block its scope, makes a cell of each local a
//! block inside reads, and inlines list, set and dict comprehensions into the block around
//! them.

mod cells;
mod inline;
mod names;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use typy_parser::SyntaxError;

use crate::table::{BlockId, Blocks, Scope, TableKind};

use cells::{analyze_cells, drop_class_free};
use inline::CLASS_NAMES;

/// A set of names, as CPython's analysis keeps them in a `set`.
type Names = HashSet<String>;

/// Decides the scope of every name of the module whose blocks the first pass made, and
/// returns the first error CPython's analysis raises.
pub(crate) fn analyze(blocks: &mut Blocks, module: BlockId) -> Result<(), SyntaxError> {
    Analyzer { blocks }
        .analyze_block(module, Visible::default(), None)
        .map(drop)
}

/// What the blocks around a block let it see, CPython's `bound` and `type_params`: each
/// block takes a copy, so siblings never see one another's changes. CPython also passes
/// down the names declared `global` around, but in 3.15 that set decides nothing: a name
/// found in it and a name not found are both `GlobalImplicit`, so it is not kept.
#[derive(Debug, Clone, Default)]
struct Visible {
    /// The names the function-like blocks around bind, none for the module.
    bound: Option<Names>,
    /// The type parameters around.
    type_params: Names,
}

/// What the analysis of a block's own names decides, CPython's `scopes`, `local` and
/// `free`.
#[derive(Debug, Default)]
struct Decided {
    /// The scope of each name.
    scopes: HashMap<String, Scope>,
    /// The names the block binds.
    local: Names,
    /// The names the block reads from a block around it.
    free: Names,
}

/// The blocks of a module under analysis.
struct Analyzer<'blocks> {
    blocks: &'blocks mut Blocks,
}

impl Analyzer<'_> {
    /// Analyses the block `id`, which sees `visible`, and the class `class_entry` when it
    /// can see one, then the blocks inside it, as CPython's `analyze_block` does, and
    /// returns the names it and the blocks inside it read from the blocks around.
    fn analyze_block(
        &mut self,
        id: BlockId,
        mut visible: Visible,
        class_entry: Option<BlockId>,
    ) -> Result<Names, SyntaxError> {
        let kind = self.blocks[id].kind;
        let class = kind == TableKind::Class;
        // A class's own names are not visible in the blocks inside it, so they see what
        // the class saw before its names were analysed.
        let before_class = class.then(|| visible.bound.clone().unwrap_or_default());
        let mut decided = Decided::default();
        let symbols = self.blocks[id].symbols().to_vec();
        for (name, flags) in &symbols {
            self.analyze_name(id, name, *flags, &mut visible, &mut decided, class_entry)?;
        }
        let bound = if let Some(mut bound) = before_class {
            bound.extend(CLASS_NAMES.map(str::to_owned));
            bound
        } else {
            let mut bound = if kind.is_function_like() {
                decided.local.clone()
            } else {
                Names::new()
            };
            bound.extend(visible.bound.iter().flatten().cloned());
            bound
        };
        let inner = Visible {
            bound: Some(bound),
            type_params: visible.type_params.clone(),
        };
        let (mut free, inlined_cells) =
            self.analyze_children(id, class_entry, &inner, &mut decided.scopes)?;
        if kind.is_function_like() {
            analyze_cells(&mut decided.scopes, &mut free, &inlined_cells);
        } else if class {
            drop_class_free(&mut free);
        }
        let class_like = class || self.blocks[id].can_see_class_scope;
        let scopes = std::mem::take(&mut decided.scopes);
        self.update_symbols(id, scopes, &free, &inlined_cells, class_like);
        decided.free.extend(free);
        Ok(decided.free)
    }

    /// Analyses the children of the block `id` in order, each seeing `inner`, and inlines
    /// each list, set or dict comprehension among them, unless the block can see a class,
    /// before the next is analysed, as CPython does. Returns the names the children read
    /// from the blocks around, and the cells of the inlined comprehensions.
    fn analyze_children(
        &mut self,
        id: BlockId,
        class_entry: Option<BlockId>,
        inner: &Visible,
        scopes: &mut HashMap<String, Scope>,
    ) -> Result<(Names, Names), SyntaxError> {
        let parent = &self.blocks[id];
        let class = parent.kind == TableKind::Class;
        let parent_sees_class = parent.can_see_class_scope;
        let children = parent.children.clone();
        let mut free = Names::new();
        let mut inlined_cells = Names::new();
        let mut kept = Vec::with_capacity(children.len());
        for child in children {
            let block = &self.blocks[child];
            let child_class = if !block.can_see_class_scope {
                None
            } else if class {
                Some(id)
            } else {
                class_entry
            };
            let inline = block.comprehension.is_some() && !block.generator && !parent_sees_class;
            let mut child_free = self.analyze_block(child, inner.clone(), child_class)?;
            if inline {
                self.inline_comprehension(id, child, scopes, &mut child_free, &mut inlined_cells);
                self.blocks[child].inlined = true;
                // The comprehension's table leaves the tree, and its children take its place.
                kept.extend(self.blocks[child].children.iter().copied());
            } else {
                kept.push(child);
            }
            free.extend(child_free);
        }
        self.blocks[id].children = kept;
        Ok((free, inlined_cells))
    }
}
