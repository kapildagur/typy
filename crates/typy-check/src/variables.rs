//! Module variables: each bound by its first assignment or annotation, which fixes its
//! type (TYP-04, TYP-05), and assigned again only with a value of that type. Locals of
//! functions follow the same rules.

use std::ops::Range;

use typy_diagnostics::{Code, Diagnostic, Help};
use typy_resolve::Symbol;
use typy_types::{Type, TypeId};

use crate::planned;
use crate::program::{Bound, Checker};

/// The classes a variable may hold in this release, which TyIR lays out.
const HELD: [&str; 3] = ["int", "str", "NoneType"];

impl Checker<'_> {
    /// Returns the index of the module variable `name`, if a statement checked so far
    /// binds or declares it.
    pub(crate) fn variable(&self, name: &str) -> Option<usize> {
        self.variables.iter().position(|bound| bound.name == name)
    }

    /// Returns whether a statement of the module binds `name`, which makes it a module
    /// variable everywhere in the module, also before that statement.
    pub(crate) fn binds(&self, name: &str) -> bool {
        self.names.symbol(name).is_some_and(Symbol::is_assigned)
    }

    /// Adds the variable `name` of type `ty`, fixed at `fixed`, assigned or only declared,
    /// and returns its index.
    pub(crate) fn declare(
        &mut self,
        name: &str,
        ty: TypeId,
        fixed: Range<u32>,
        assigned: bool,
    ) -> usize {
        self.variables.push(Bound {
            name: name.to_owned(),
            ty,
            fixed,
            assigned,
        });
        self.variables.len() - 1
    }

    /// Assigns a value of type `ty`, written at `value`, to the variable `name`, which a
    /// binding before fixed, when its type is assignable to the variable's, and returns
    /// the variable's index.
    pub(crate) fn rebind(&mut self, name: &str, ty: TypeId, value: Range<u32>) -> Option<usize> {
        let index = self.variable(name).expect("the variable is bound");
        let fixed = self.variables[index].ty;
        if !self.types.is_assignable(ty, fixed) {
            let given = described(&self.types.display(ty));
            let message = format!(
                "'{name}' is {} here, and is assigned {given}",
                described(&self.types.display(fixed)),
            );
            let diagnostic = Diagnostic::error(Code::TYPE_CHANGED, message, value)
                .with_span_label(given)
                .with_help(Help::new(
                    "TyPy fixes a variable's type at its first assignment",
                ));
            let fixed = self.variables[index].fixed.clone();
            return self.refuse(fixed_here(diagnostic, fixed));
        }
        self.variables[index].assigned = true;
        Some(index)
    }

    /// Returns `ty` when a variable of it can be held in this release, else refuses it,
    /// written at `place`, as planned and returns `Error`, which silences what follows
    /// from the variable.
    pub(crate) fn held(&mut self, ty: TypeId, place: typy_lexer::Span) -> TypeId {
        let error = self.types.intern(Type::Error);
        let class = self.types.class_of(ty);
        let held = class.is_some_and(|class| HELD.contains(&self.types.class(class).name()));
        if held || ty == error {
            return ty;
        }
        let display = self.types.display(ty);
        let release = if display == "object" { "0.11" } else { "0.5" };
        let feature = format!("variables of type '{display}' are");
        self.diagnostics
            .push(planned::planned(&feature, release, place));
        error
    }
}

/// Returns `diagnostic` with a label at `fixed`, the binding that fixed the type.
pub(crate) fn fixed_here(diagnostic: Diagnostic, fixed: Range<u32>) -> Diagnostic {
    diagnostic.with_label(fixed, "its type is fixed here")
}

/// Returns a type as a sentence names a value of it: `an int`, `a str`, `None`.
fn described(display: &str) -> String {
    match display.chars().next() {
        _ if display == "None" => display.to_owned(),
        Some('a' | 'e' | 'i' | 'o' | 'u') => format!("an {display}"),
        _ => format!("a {display}"),
    }
}
