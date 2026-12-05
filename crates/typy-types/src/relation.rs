//! How types relate: when a class derives from another, when a value of one type goes
//! where another is expected, and the union and the join of types.

#[cfg(test)]
mod tests;

use crate::ids::{ClassId, TypeId};
use crate::types::{Type, TypeTable};

impl TypeTable {
    /// Returns whether `class` is `of` or derives from it.
    #[must_use]
    pub fn is_subclass(&self, class: ClassId, of: ClassId) -> bool {
        let mut current = Some(class);
        while let Some(id) = current {
            if id == of {
                return true;
            }
            current = self.class(id).base();
        }
        false
    }

    /// Returns whether a value of type `from` may go where a value of type `to` is
    /// expected: the rules of section 4 of the checker's design.
    #[must_use]
    pub fn is_assignable(&self, from: TypeId, to: TypeId) -> bool {
        if from == to {
            return true;
        }
        match (self.get(from), self.get(to)) {
            (Type::Never | Type::Error, _) | (_, Type::Error) => true,
            (_, &Type::Instance(class)) if self.class(class).base().is_none() => true,
            (Type::Union(members), _) => {
                members.iter().all(|&member| self.is_assignable(member, to))
            }
            (_, Type::Union(members)) => members
                .iter()
                .any(|&member| self.is_assignable(from, member)),
            (&Type::Instance(class), &Type::Instance(expected)) => {
                self.is_subclass(class, expected) || self.is_promoted(class, expected)
            }
            _ => false,
        }
    }

    /// Returns whether `class`, or a class it derives from, is promoted to `to`.
    fn is_promoted(&self, class: ClassId, to: ClassId) -> bool {
        let mut current = Some(class);
        while let Some(id) = current {
            if self.promotes(id, to) {
                return true;
            }
            current = self.class(id).base();
        }
        false
    }

    /// Returns the union of `members`: unions inside it flattened, `Never` dropped, a
    /// member whose class derives from another member's dropped, the rest in the order
    /// they first appear; `Error` when a member is, `Never` when none is left, and the
    /// member itself when one is.
    pub fn union(&mut self, members: &[TypeId]) -> TypeId {
        let mut flat: Vec<TypeId> = Vec::new();
        for &member in members {
            match self.get(member) {
                Type::Union(inner) => flat.extend(inner.iter().copied()),
                Type::Error => return self.intern(Type::Error),
                _ => flat.push(member),
            }
        }
        let mut kept: Vec<TypeId> = Vec::new();
        for &member in &flat {
            let never = matches!(self.get(member), Type::Never);
            let subsumed = flat
                .iter()
                .any(|&other| other != member && self.derives(member, other));
            if !never && !subsumed && !kept.contains(&member) {
                kept.push(member);
            }
        }
        match kept.as_slice() {
            [] => self.intern(Type::Never),
            &[member] => member,
            _ => self.intern(Type::Union(kept)),
        }
    }

    /// Returns whether `member` is an instance of a class derived from `other`'s.
    fn derives(&self, member: TypeId, other: TypeId) -> bool {
        match (self.get(member), self.get(other)) {
            (&Type::Instance(class), &Type::Instance(of)) => self.is_subclass(class, of),
            _ => false,
        }
    }

    /// Returns the join of `left` and `right`, the type of a conditional expression: the
    /// one the other is assignable to, so mixed numbers take the wider number type, else
    /// their union.
    pub fn join(&mut self, left: TypeId, right: TypeId) -> TypeId {
        if self.is_assignable(left, right) {
            right
        } else if self.is_assignable(right, left) {
            left
        } else {
            self.union(&[left, right])
        }
    }
}
