//! The inlining of a list, set or dict comprehension into the block around it, CPython's
//! `inline_comprehension` (PEP 709).

use std::collections::HashMap;

use super::{Analyzer, Names};
use crate::table::{BlockId, Flags, Scope, TableKind};

/// The names a class block makes for the blocks inside it and never passes up, CPython's
/// special case of `__class__`, `__classdict__` and `__conditional_annotations__`.
pub(super) const CLASS_NAMES: [&str; 3] =
    ["__class__", "__classdict__", "__conditional_annotations__"];

impl Analyzer<'_> {
    /// Moves the names of the analysed comprehension `comprehension` into the block
    /// `parent`, as CPython's `inline_comprehension` does. A name the parent does not hold
    /// is copied with its flags and scope; a cell of the comprehension, or of one inlined
    /// into it, is recorded in `inlined_cells`. A name the parent binds is no longer free in
    /// `free`, unless a block inside the comprehension reads it. A class name of
    /// `CLASS_NAMES` that is free in a comprehension inlined into a class is a global of the
    /// class. The comprehension's parameter `.0` stays behind.
    ///
    /// CPython also takes such a class name out of `free`, unless a block inside the
    /// comprehension reads it, which decides whether the class makes its `__class__` cell,
    /// and deletes it from the comprehension's table, which has left the tree. The class
    /// takes the class names out of `free` itself, and the tables record neither, so
    /// neither is done here.
    pub(super) fn inline_comprehension(
        &mut self,
        parent: BlockId,
        comprehension: BlockId,
        scopes: &mut HashMap<String, Scope>,
        free: &mut Names,
        inlined_cells: &mut Names,
    ) {
        let in_class = self.blocks[parent].kind == TableKind::Class;
        let symbols = self.blocks[comprehension].symbols().to_vec();
        for (name, flags) in symbols {
            if flags.contains(Flags::DEF_PARAM) {
                continue;
            }
            let mut scope = self.blocks[comprehension].scopes[&name];
            if scope == Scope::Cell || flags.contains(Flags::DEF_COMP_CELL) {
                inlined_cells.insert(name.clone());
            }
            if scope == Scope::Free && in_class && CLASS_NAMES.contains(&name.as_str()) {
                scope = Scope::GlobalImplicit;
            }
            let block = &mut self.blocks[parent];
            let Some(existing) = block.flags(&name) else {
                block.set_flags(&name, flags);
                scopes.insert(name, scope);
                continue;
            };
            // A use of a binding around passes up, but not of a class's, which a
            // comprehension cannot see.
            let used = flags.contains(Flags::USE) && !existing.contains(Flags::USE);
            if scope == Scope::Free && !in_class && used {
                block.set_flags(&name, existing | Flags::USE);
            }
            // A name free in the comprehension that the parent binds is now the parent's
            // local, unless a block inside the comprehension still reads it.
            if existing.intersects(Flags::DEF_BOUND)
                && !in_class
                && !self.is_free_in_any_child(comprehension, &name)
            {
                free.remove(&name);
            }
        }
    }

    /// Returns whether a block inside `id` has `name` as a free variable, CPython's
    /// `is_free_in_any_child`.
    fn is_free_in_any_child(&self, id: BlockId, name: &str) -> bool {
        self.blocks[id]
            .children
            .iter()
            .any(|&child| self.blocks[child].scopes.get(name) == Some(&Scope::Free))
    }
}
