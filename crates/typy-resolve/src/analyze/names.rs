//! The scope of one name of a block, CPython's `analyze_name`, and the errors of `global`
//! and `nonlocal` it raises.

use typy_parser::{ErrorClass, SyntaxError};

use super::{Analyzer, Decided, Visible};
use crate::table::{BlockId, Flags, Scope};

impl Analyzer<'_> {
    /// Decides the scope of `name`, whose flags in the block `id` are `flags`, and
    /// records what the blocks inside the block see of it, as CPython's `analyze_name`
    /// does. The first rule that applies decides:
    ///
    /// 1. `global` makes it `GlobalExplicit`, refused with `nonlocal` too.
    /// 2. `nonlocal` makes it `Free`, refused at module level, where no block around binds
    ///    it, and for a type parameter.
    /// 3. A binding makes it `Local`.
    /// 4. In a block that can see the class `class_entry`, the class's `global` makes it
    ///    `GlobalExplicit`, and its binding `GlobalImplicit`.
    /// 5. A binding in a function-like block around makes it `Free`.
    /// 6. Otherwise it is `GlobalImplicit`.
    pub(super) fn analyze_name(
        &self,
        id: BlockId,
        name: &str,
        flags: Flags,
        visible: &mut Visible,
        decided: &mut Decided,
        class_entry: Option<BlockId>,
    ) -> Result<(), SyntaxError> {
        let scope = if flags.contains(Flags::DEF_GLOBAL) {
            if flags.contains(Flags::DEF_NONLOCAL) {
                return Err(self.error_at_directive(
                    id,
                    name,
                    format!("name '{name}' is nonlocal and global"),
                ));
            }
            if let Some(bound) = &mut visible.bound {
                bound.remove(name);
            }
            Scope::GlobalExplicit
        } else if flags.contains(Flags::DEF_NONLOCAL) {
            let Some(bound) = &visible.bound else {
                return Err(self.error_at_directive(
                    id,
                    name,
                    "nonlocal declaration not allowed at module level".to_owned(),
                ));
            };
            if !bound.contains(name) {
                return Err(self.error_at_directive(
                    id,
                    name,
                    format!("no binding for nonlocal '{name}' found"),
                ));
            }
            if visible.type_params.contains(name) {
                return Err(self.error_at_directive(
                    id,
                    name,
                    format!("nonlocal binding not allowed for type parameter '{name}'"),
                ));
            }
            decided.free.insert(name.to_owned());
            Scope::Free
        } else if flags.intersects(Flags::DEF_BOUND) {
            decided.local.insert(name.to_owned());
            if flags.contains(Flags::DEF_TYPE_PARAM) {
                visible.type_params.insert(name.to_owned());
            } else {
                visible.type_params.remove(name);
            }
            Scope::Local
        } else {
            self.scope_of_use(name, visible, decided, class_entry)
        };
        decided.scopes.insert(name.to_owned(), scope);
        Ok(())
    }

    /// Returns the scope of a name the block uses and does not bind or declare: rules 4 to
    /// 6 of `analyze_name`. A name the class `class_entry` binds is looked up in the
    /// class's namespace and the globals only, not in a function around the class.
    fn scope_of_use(
        &self,
        name: &str,
        visible: &Visible,
        decided: &mut Decided,
        class_entry: Option<BlockId>,
    ) -> Scope {
        if let Some(class) = class_entry {
            let class_flags = self.blocks[class].flags(name).unwrap_or_default();
            if class_flags.contains(Flags::DEF_GLOBAL) {
                return Scope::GlobalExplicit;
            }
            if class_flags.intersects(Flags::DEF_BOUND)
                && !class_flags.contains(Flags::DEF_NONLOCAL)
            {
                return Scope::GlobalImplicit;
            }
        }
        if visible
            .bound
            .as_ref()
            .is_some_and(|bound| bound.contains(name))
        {
            decided.free.insert(name.to_owned());
            return Scope::Free;
        }
        Scope::GlobalImplicit
    }

    /// Returns a `SyntaxError` with `message`, placed at the first `global` or `nonlocal`
    /// statement of `name` in the block `id`, or the walrus that declared it there, as
    /// CPython's `error_at_directive` places it.
    fn error_at_directive(&self, id: BlockId, name: &str, message: String) -> SyntaxError {
        let directive = self.blocks[id]
            .directives
            .iter()
            .find(|directive| directive.name == name)
            .expect("the first pass records a directive with each global and nonlocal name");
        SyntaxError::new(ErrorClass::SyntaxError, message, directive.span)
    }
}
