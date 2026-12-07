//! How an instance finds a method of a built-in class: on its class, or the nearest
//! class it derives from, that declares the method, whether TyPy runs that declaration
//! or a later release plans it (ADR-0051). A planned method so hides its bases' methods
//! of the same name, as the method CPython defines on the class does.

use typy_types::{ClassId, Signature};

use crate::builtins::Planned;
use crate::program::Checker;

/// A method an instance finds: the class that declares it, the overloads TyPy runs, and
/// the overloads a later release plans, either of which may be empty.
pub(super) struct Found<'table> {
    pub(super) owner: ClassId,
    pub(super) overloads: &'table [Signature],
    pub(super) planned: &'table [Planned],
}

impl Checker<'_> {
    /// Returns the method `name` an instance of `class` finds, or `None` when neither
    /// the class nor a class it derives from declares it.
    pub(super) fn find_method(&self, class: ClassId, name: &str) -> Option<Found<'_>> {
        let mut current = Some(class);
        while let Some(id) = current {
            let class = self.types.class(id);
            let overloads = class.own_method(name).unwrap_or_default();
            let planned = self.builtins.planned_method(id, name);
            if !overloads.is_empty() || !planned.is_empty() {
                return Some(Found {
                    owner: id,
                    overloads,
                    planned,
                });
            }
            current = class.base();
        }
        None
    }
}
