//! The end of a block's analysis: its cells, the names a class keeps, and the scopes it
//! records, CPython's `analyze_cells`, `drop_class_free` and `update_symbols`.

use std::collections::HashMap;

use super::inline::CLASS_NAMES;
use super::{Analyzer, Names};
use crate::table::{BlockId, Flags, Scope};

/// Makes a cell of each local of a function-like block that a block inside it reads, in
/// `free`, or that an inlined comprehension kept as a cell, and takes it out of `free`, as
/// the block provides its binding.
pub(super) fn analyze_cells(
    scopes: &mut HashMap<String, Scope>,
    free: &mut Names,
    inlined_cells: &Names,
) {
    for (name, scope) in scopes.iter_mut() {
        if *scope == Scope::Local && (free.contains(name) || inlined_cells.contains(name)) {
            *scope = Scope::Cell;
            free.remove(name);
        }
    }
}

/// Takes out of `free` the names a class makes for the blocks inside it, which go no
/// further up.
pub(super) fn drop_class_free(free: &mut Names) {
    for name in CLASS_NAMES {
        free.remove(name);
    }
}

impl Analyzer<'_> {
    /// Records the scopes of the block `id`, as CPython's `update_symbols` does: a name an
    /// inlined comprehension keeps as a cell gains `DEF_COMP_CELL`. Then, for each name in
    /// `free` that a block inside reads: one the block holds gains `DEF_FREE_CLASS` in a
    /// class or a block that can see one, and any other is added as `Free` with no flags,
    /// as the block passes it through.
    ///
    /// CPython skips a name of `free` that no function-like block around binds, as a
    /// global. There is none: a block reads as free only a name that it or a block around
    /// it binds, the module's children read none, and a name a block declares global it
    /// holds.
    pub(super) fn update_symbols(
        &mut self,
        id: BlockId,
        scopes: HashMap<String, Scope>,
        free: &Names,
        inlined_cells: &Names,
        class_like: bool,
    ) {
        let block = &mut self.blocks[id];
        for (name, flags) in block.symbols_mut() {
            if inlined_cells.contains(name) {
                *flags |= Flags::DEF_COMP_CELL;
            }
        }
        block.scopes = scopes;
        for name in free {
            if let Some(flags) = block.flags(name) {
                if class_like {
                    block.set_flags(name, flags | Flags::DEF_FREE_CLASS);
                }
                continue;
            }
            block.set_flags(name, Flags::empty());
            block.scopes.insert(name.clone(), Scope::Free);
        }
    }
}
