//! Module variables: a global for each one that holds a value, an assignment that moves
//! or retains its value into each target, a read that borrows it, and the clearing of
//! each when `__main__` ends, in the reverse order of first binding, as CPython clears a
//! module that finishes (NFR-17).

use typy_ir::{Module, Ty};

use crate::lowerer::Lowerer;
use crate::ownership::Lowered;

impl Lowerer<'_> {
    /// Adds to `module` a global for each module variable whose type takes storage.
    pub(crate) fn declare(&self, module: &mut Module) {
        for variable in self.variables {
            let ty = self.representation(variable.ty());
            if ty != Ty::None {
                module.add_global(variable.name(), ty);
            }
        }
    }

    /// Binds `value` to each of `targets` in order: the last target takes the reference
    /// the frame owns, and each other target, or every target of a value the frame
    /// borrows, a reference of its own.
    pub(crate) fn assign(&mut self, targets: &[usize], value: Lowered) {
        let Some(held) = value.value else {
            return;
        };
        for (position, &target) in targets.iter().enumerate() {
            let moves = value.owned && position == targets.len() - 1;
            if !moves {
                self.builder.retain(held);
            }
            self.builder
                .global_store(self.variables[target].name(), held);
        }
    }

    /// Returns the value of the module variable `index`, which the frame borrows, or none
    /// for a variable of `None`.
    pub(crate) fn read(&mut self, index: usize) -> Lowered {
        let variable = &self.variables[index];
        match self.representation(variable.ty()) {
            Ty::None => Lowered::NOTHING,
            ty => Lowered::borrowed(self.builder.global_load(variable.name(), ty)),
        }
    }

    /// Clears each module variable that holds a value, the last bound first.
    pub(crate) fn clear(&mut self) {
        for variable in self.variables.iter().rev() {
            if self.representation(variable.ty()) != Ty::None {
                self.builder.global_clear(variable.name());
            }
        }
    }
}
