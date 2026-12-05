//! A class: its name, the class it derives from, and its methods, each with the
//! signatures of its overloads.

use crate::ids::ClassId;
use crate::signature::Signature;

/// A class, built in or of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Class {
    name: String,
    base: Option<ClassId>,
    methods: Vec<(String, Vec<Signature>)>,
}

impl Class {
    pub(crate) fn new(name: String, base: Option<ClassId>) -> Self {
        Self {
            name,
            base,
            methods: Vec::new(),
        }
    }

    pub(crate) fn add_method(&mut self, name: String, overloads: Vec<Signature>) {
        self.methods.push((name, overloads));
    }

    /// Returns the class's name, such as `int`.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the class it derives from, or `None` for `object`, the root of every
    /// class.
    #[must_use]
    pub const fn base(&self) -> Option<ClassId> {
        self.base
    }

    /// Returns the signatures of the method `name` this class defines itself, one for
    /// each overload, in order.
    #[must_use]
    pub fn own_method(&self, name: &str) -> Option<&[Signature]> {
        self.methods
            .iter()
            .find(|(method, _)| method == name)
            .map(|(_, overloads)| overloads.as_slice())
    }
}
