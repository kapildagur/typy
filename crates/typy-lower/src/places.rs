//! The places a value is kept in between expressions: a module variable, a local or a
//! parameter, a function's result, and the join of `a if c else b`, of `and` and `or`,
//! and of `min` and `max`. A `float` place an `int` can reach holds either, a union
//! told apart by its tag (ADR-0015). Which places do is found by lowering the module:
//! a lowering records each `float` place it gives an `int`, or a union, and the module
//! is lowered again with those places unions, until no lowering records one, as each
//! place only ever goes from a `float` to a union.

use std::collections::HashSet;

use typy_ir::Ty;

/// A place a value is kept in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    /// The module variable of the index.
    Global(usize),
    /// The local of the index, parameters first, of the function of the index, or of
    /// the module's code for none.
    Local {
        function: Option<usize>,
        index: usize,
    },
    /// The result of the function of the index.
    Result(usize),
    /// The join of the expression at the address, which the typed module keeps in one
    /// place while it is lowered.
    Join(usize),
}

/// The union of an `int` and a `float`, which a `float` place an `int` reaches holds.
pub(crate) fn number() -> Ty {
    Ty::Union(vec![Ty::Int, Ty::Float])
}

/// The places that hold a union.
#[derive(Debug, Clone, Default)]
pub(crate) struct Plan {
    unions: HashSet<Place>,
}

impl Plan {
    /// Returns the TyIR type of `place`, whose value's class is held as `declared`: a
    /// union for a `float` place an `int` reaches, else `declared` itself.
    pub(crate) fn ty(&self, place: Place, declared: Ty) -> Ty {
        if declared == Ty::Float && self.unions.contains(&place) {
            number()
        } else {
            declared
        }
    }

    /// Adds `found` to the places that hold a union, and returns whether any is new.
    pub(crate) fn widen(&mut self, found: impl IntoIterator<Item = Place>) -> bool {
        let before = self.unions.len();
        self.unions.extend(found);
        self.unions.len() > before
    }
}
