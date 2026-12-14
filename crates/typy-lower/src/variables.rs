//! Variables: a global for each module variable that holds a value, a local for each of
//! a function's, an assignment that moves or retains its value into each target, a read
//! that borrows it, and the clearing of each global when `__main__` ends, in the reverse
//! order of first binding, as CPython clears a module that finishes (NFR-17).

use typy_check::Target;
use typy_ir::{Module, Ty};

use crate::lowerer::Lowerer;
use crate::ownership::Lowered;
use crate::places::Place;

impl Lowerer<'_> {
    /// Adds to `module` a global for each module variable whose type takes storage.
    pub(crate) fn declare(&self, module: &mut Module) {
        for (index, variable) in self.variables.iter().enumerate() {
            let ty = self.place_ty(Place::Global(index), variable.ty());
            if ty != Ty::None {
                module.add_global(variable.name(), ty);
            }
        }
    }

    /// Binds `value` to each of `targets` in order: the last target takes the reference
    /// the frame owns, and each other target, or every target of a value the frame
    /// borrows, a reference of its own, each as its place keeps it. A local releases the
    /// value it held, which it owns.
    pub(crate) fn assign(&mut self, targets: &[Target], value: Lowered) {
        let Some(held) = value.value else {
            return;
        };
        for (position, &target) in targets.iter().enumerate() {
            let moves = value.owned && position == targets.len() - 1;
            if !moves {
                self.retain(held);
            }
            let (place, ty) = self.place(target);
            let kept = self.kept(place, &ty, Lowered::owned(held));
            let stored = kept.value.expect("a kept value exists");
            match target {
                Target::Global(index) => {
                    self.builder
                        .global_store(self.variables[index].name(), stored);
                }
                Target::Local(index) => {
                    let owned = self.owning(stored);
                    let old = std::mem::replace(&mut self.locals[index], owned);
                    old.release(&mut self.builder);
                }
            }
        }
    }

    /// Returns the place of the variable `target` and its TyIR type.
    fn place(&self, target: Target) -> (Place, Ty) {
        match target {
            Target::Global(index) => {
                let place = Place::Global(index);
                (place, self.place_ty(place, self.variables[index].ty()))
            }
            Target::Local(index) => {
                let place = Place::Local {
                    function: self.function,
                    index,
                };
                (place, self.local_types[index].clone())
            }
        }
    }

    /// Returns the value of the variable `target`, which the frame borrows, or none for a
    /// variable of `None`.
    pub(crate) fn read(&mut self, target: Target) -> Lowered {
        match target {
            Target::Local(index) => Lowered {
                owned: false,
                ..self.locals[index]
            },
            Target::Global(index) => {
                let variable = &self.variables[index];
                match self.place_ty(Place::Global(index), variable.ty()) {
                    Ty::None => Lowered::NOTHING,
                    ty => Lowered::borrowed(self.builder.global_load(variable.name(), ty)),
                }
            }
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
