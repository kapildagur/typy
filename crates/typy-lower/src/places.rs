//! The places a value is kept in between expressions: a module variable, a local or a
//! parameter, a function's result, and the join of `a if c else b` and of `and` and
//! `or`. A place of a class another class goes into keeps that class too, as CPython
//! keeps it: a `float` place an `int` reaches (ADR-0015, TYP-11), and an `int` or a
//! `float` place a `bool` reaches (TYP-46), holds a union of the classes, told apart by
//! its tag. Which places do is found by lowering the module: a lowering records each
//! place it gives a value of a class the place does not hold yet, and the module is
//! lowered again with those places holding it, until no lowering records one, as a
//! place only ever gains classes.

#[cfg(test)]
mod tests;

use std::collections::HashMap;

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

/// The order of the members of a union of numbers, so one set of classes is one type.
const ORDER: [Ty; 3] = [Ty::Int, Ty::Float, Ty::Bool];

/// Returns the type of a value of any of the types `types`, each a member or a union:
/// the one type when they are one, else the union of their members in the order of
/// `ORDER`.
pub(crate) fn union_of<'ty>(types: impl IntoIterator<Item = &'ty Ty>) -> Ty {
    let mut members: Vec<Ty> = Vec::new();
    for ty in types {
        for member in ty.members() {
            if !members.contains(member) {
                members.push(member.clone());
            }
        }
    }
    members.sort_by_key(|member| ORDER.iter().position(|ordered| ordered == member));
    if members.len() == 1 {
        return members.remove(0);
    }
    Ty::Union(members)
}

/// The classes places hold beyond the one each is declared to hold.
#[derive(Debug, Clone, Default)]
pub(crate) struct Plan {
    gained: HashMap<Place, Vec<Ty>>,
}

impl Plan {
    /// Returns the TyIR type of `place`, whose value's class is held as `declared`: the
    /// union of `declared` and the classes the place gained, else `declared` itself.
    pub(crate) fn ty(&self, place: Place, declared: Ty) -> Ty {
        match self.gained.get(&place) {
            Some(gained) => union_of(std::iter::once(&declared).chain(gained)),
            None => declared,
        }
    }

    /// Adds each class `found` gives a place, and returns whether any is new.
    pub(crate) fn widen(&mut self, found: impl IntoIterator<Item = (Place, Ty)>) -> bool {
        let mut new = false;
        for (place, ty) in found {
            let gained = self.gained.entry(place).or_default();
            for member in ty.members() {
                if !gained.contains(member) {
                    gained.push(member.clone());
                    new = true;
                }
            }
        }
        new
    }
}
