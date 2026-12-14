//! Variables, of the module and of a function: each bound by its first assignment or
//! annotation, which fixes its type (TYP-04, TYP-05), and assigned again only with a value
//! of that type. In a function, a name its table makes local is a local, and any other a
//! module variable, as Python scopes them.

use std::ops::Range;

use typy_diagnostics::{Code, Diagnostic, Help};
use typy_resolve::{Scope, Symbol};
use typy_types::{Type, TypeId};

use crate::planned;
use crate::program::{Bound, Checker};
use crate::typed::Target;

/// The classes a variable may hold in this release, which TyIR lays out.
const HELD: [&str; 5] = ["int", "bool", "float", "str", "NoneType"];

/// The release that lets a variable hold a class of the stub not in `HELD`, by the
/// class's name; any other waits for 0.11, with the rest of the built-in classes.
const HELD_LATER: [(&str, &str); 2] = [("object", "0.11"), ("range", "0.7")];

impl Checker<'_> {
    /// Returns where the variable `name` is held, if a statement checked so far binds or
    /// declares it: a local of the function being checked, or a module variable.
    pub(crate) fn place(&self, name: &str) -> Option<Target> {
        let position = |bound: &[Bound]| bound.iter().position(|bound| bound.name == name);
        match &self.scope {
            Some(scope) if self.is_local(name) => position(&scope.locals).map(Target::Local),
            _ => position(&self.variables).map(Target::Global),
        }
    }

    /// Returns whether `name` is a local of the function being checked, as its table says;
    /// at module level no name is.
    pub(crate) fn is_local(&self, name: &str) -> bool {
        self.scope.as_ref().is_some_and(|scope| {
            scope
                .table
                .symbol(name)
                .is_some_and(|symbol| symbol.scope() == Scope::Local)
        })
    }

    /// Returns whether a statement of the module binds `name`, which makes it a module
    /// variable everywhere in the module, also before that statement.
    pub(crate) fn binds(&self, name: &str) -> bool {
        self.names.symbol(name).is_some_and(Symbol::is_assigned)
    }

    /// Returns the variable at `place`.
    pub(crate) fn bound(&self, place: Target) -> &Bound {
        match place {
            Target::Global(index) => &self.variables[index],
            Target::Local(index) => &self.scope.as_ref().expect("a function").locals[index],
        }
    }

    /// Returns the variable at `place`, to change it.
    fn bound_mut(&mut self, place: Target) -> &mut Bound {
        match place {
            Target::Global(index) => &mut self.variables[index],
            Target::Local(index) => &mut self.scope.as_mut().expect("a function").locals[index],
        }
    }

    /// Adds the variable `name` of type `ty`, fixed at `fixed`, assigned or only declared:
    /// a local in a function, else a module variable. Returns where it is held.
    pub(crate) fn declare(
        &mut self,
        name: &str,
        ty: TypeId,
        fixed: Range<u32>,
        assigned: bool,
    ) -> Target {
        let bound = Bound {
            name: name.to_owned(),
            ty,
            fixed,
            assigned,
            assigned_at: assigned.then_some(self.statement),
        };
        if let Some(scope) = &mut self.scope {
            scope.locals.push(bound);
            return Target::Local(scope.locals.len() - 1);
        }
        self.variables.push(bound);
        Target::Global(self.variables.len() - 1)
    }

    /// Assigns a value of type `ty`, written at `value`, to the variable at `place`, which
    /// a binding before fixed, when its type is assignable to the variable's, and returns
    /// `place`.
    pub(crate) fn rebind(
        &mut self,
        place: Target,
        ty: TypeId,
        value: Range<u32>,
    ) -> Option<Target> {
        let bound = self.bound(place);
        let (name, fixed) = (bound.name.clone(), bound.ty);
        if let Some(refusal) = self.widening(ty, fixed, value.clone()) {
            // The value is of the right kind, so a read of the variable is not reported
            // again as unassigned (DIA-07).
            self.assigned(place);
            return self.refuse(refusal);
        }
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
            let fixed = self.bound(place).fixed.clone();
            return self.refuse(fixed_here(diagnostic, fixed));
        }
        self.assigned(place);
        Some(place)
    }

    /// Marks the variable at `place` assigned by the statement being checked.
    fn assigned(&mut self, place: Target) {
        let statement = self.statement;
        let bound = self.bound_mut(place);
        bound.assigned = true;
        bound.assigned_at.get_or_insert(statement);
    }

    /// Returns the refusal of a value of `from` going to a place of `to`, written at
    /// `span`, when the place is of a class the value's widens to: a `bool` where a class
    /// it derives from, such as `int`, or a `float` is expected, as the place would write
    /// `1` where CPython writes `True`. An `int` where a `float` is expected is accepted:
    /// the place keeps it an `int`, as CPython does (ADR-0015).
    pub(crate) fn widening(
        &mut self,
        from: TypeId,
        to: TypeId,
        span: Range<u32>,
    ) -> Option<Diagnostic> {
        let boolean = self.boolean()?;
        let error = self.types.intern(Type::Error);
        // An `int` where a `float` is expected keeps its own class (ADR-0015).
        let bool_widens = from == boolean
            && ![boolean, error].contains(&to)
            && self.types.display(to) != "object";
        bool_widens.then(|| {
            let feature = format!(
                "values of type '{}' where '{}' is expected are",
                self.types.display(from),
                self.types.display(to)
            );
            planned::planned(&feature, "0.5", typy_lexer::Span::new(span.start, span.end))
        })
    }

    /// Returns the release that lets a value of `ty`, which this release does not hold,
    /// be held: 0.6 for a union with `None` (TYP-08), 0.8 for another union of classes,
    /// and for a class its release in `HELD_LATER`, else 0.11.
    pub(crate) fn later_release(&mut self, ty: TypeId) -> &'static str {
        let none = self.instance("NoneType");
        if let Type::Union(members) = self.types.get(ty) {
            return if members.contains(&none) {
                "0.6"
            } else {
                "0.8"
            };
        }
        let display = self.types.display(ty);
        HELD_LATER
            .iter()
            .find(|(class, _)| *class == display)
            .map_or("0.11", |&(_, release)| release)
    }

    /// Returns the type of a `bool`, when the built-ins declare the class.
    pub(crate) fn boolean(&mut self) -> Option<TypeId> {
        let class = self.builtins.class("bool")?;
        Some(self.types.instance(class))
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
        let release = self.later_release(ty);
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
pub(crate) fn described(display: &str) -> String {
    match display.chars().next() {
        _ if display == "None" => display.to_owned(),
        Some('a' | 'e' | 'i' | 'o' | 'u') => format!("an {display}"),
        _ => format!("a {display}"),
    }
}
