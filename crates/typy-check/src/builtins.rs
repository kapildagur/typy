//! The built-ins: the classes, methods and functions of `typy-stdlib`'s stub, read into a
//! `TypeTable` (ADR-0039).

mod read;
#[cfg(test)]
mod tests;

use typy_diagnostics::Diagnostic;
use typy_types::{ClassId, Signature, TypeTable};

/// The built-in classes, with their methods, and the built-in functions, each function
/// with the signatures of its overloads; and apart from them, the overloads and methods
/// the stub declares for a later release (ADR-0051).
#[derive(Debug, Clone)]
pub struct Builtins {
    types: TypeTable,
    classes: Vec<(String, ClassId)>,
    functions: Vec<(String, Vec<Signature>)>,
    planned_functions: Vec<(String, Vec<Planned>)>,
    planned_methods: Vec<(ClassId, String, Vec<Planned>)>,
}

/// An overload or a method the stub declares with `@planned("RELEASE")`: the signature
/// its parameters give, whose result is typed `Never`, as a call of it is refused rather
/// than run, and the release that plans it.
#[derive(Debug, Clone)]
pub(crate) struct Planned {
    pub(crate) signature: Signature,
    pub(crate) release: String,
}

impl Builtins {
    /// Returns the built-ins of `typy-stdlib`'s stub. A stub the reader refuses is an
    /// internal error of TyPy's, ``TY9000``, as no program can mend it.
    pub fn load() -> Result<Self, Diagnostic> {
        read::read(typy_stdlib::BUILTINS)
    }

    /// Returns the built-ins a stub of the tests declares.
    #[cfg(test)]
    pub(crate) fn from_stub(text: &str) -> Result<Self, Diagnostic> {
        read::read(text)
    }

    /// Returns the table of the built-in classes and the types their signatures use.
    #[must_use]
    pub const fn types(&self) -> &TypeTable {
        &self.types
    }

    /// Returns the built-in class `name`, such as `int`.
    #[must_use]
    pub fn class(&self, name: &str) -> Option<ClassId> {
        self.classes
            .iter()
            .find(|(class, _)| class == name)
            .map(|&(_, id)| id)
    }

    /// Returns the signatures of the built-in function `name`, one for each overload.
    #[must_use]
    pub fn function(&self, name: &str) -> Option<&[Signature]> {
        self.functions
            .iter()
            .find(|(function, _)| function == name)
            .map(|(_, overloads)| overloads.as_slice())
    }

    /// Returns the overloads of the built-in function `name` a later release plans.
    pub(crate) fn planned_function(&self, name: &str) -> &[Planned] {
        self.planned_functions
            .iter()
            .find(|(function, _)| function == name)
            .map_or(&[], |(_, overloads)| overloads.as_slice())
    }

    /// Returns the overloads of the method `name` that `class` itself declares for a
    /// later release.
    pub(crate) fn planned_method(&self, class: ClassId, name: &str) -> &[Planned] {
        self.planned_methods
            .iter()
            .find(|(owner, method, _)| (*owner, method.as_str()) == (class, name))
            .map_or(&[], |(.., overloads)| overloads.as_slice())
    }
}
