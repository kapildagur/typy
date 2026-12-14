//! The types of a program and the table that holds them: each type interned once, so two
//! types are one exactly when their ids are equal, and the classes the types name.

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::classes::Class;
use crate::ids::{ClassId, TypeId, number};
use crate::signature::Signature;

/// What a value of a type may be.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Type {
    /// A value of the class or of a class derived from it.
    Instance(ClassId),
    /// A value of one of two or more members, flat, without repeats, in the order the
    /// members first appeared; `TypeTable::union` makes one.
    Union(Vec<TypeId>),
    /// A function or a method.
    Function(Signature),
    /// A class used as a value, such as `int` in `int("3")`.
    ClassObject(ClassId),
    /// The type of an expression that does not finish, assignable to every type.
    Never,
    /// The type of an expression the checker refused, which silences what follows.
    Error,
}

/// The types and classes of a program.
#[derive(Debug, Clone, Default)]
pub struct TypeTable {
    types: Vec<Type>,
    ids: HashMap<Type, TypeId>,
    classes: Vec<Class>,
    promotions: Vec<(ClassId, ClassId)>,
}

impl TypeTable {
    /// Returns a table without types or classes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the id of `ty`, adding it the first time it is asked for. A union is
    /// made by `union`, which keeps its members in their form.
    pub fn intern(&mut self, ty: Type) -> TypeId {
        if let Some(&id) = self.ids.get(&ty) {
            return id;
        }
        let id = TypeId(number(self.types.len()));
        self.types.push(ty.clone());
        self.ids.insert(ty, id);
        id
    }

    /// Returns the type of `id`.
    #[must_use]
    pub fn get(&self, id: TypeId) -> &Type {
        &self.types[id.0 as usize]
    }

    /// Returns the class of a value of type `id`, when the type names one class.
    #[must_use]
    pub fn class_of(&self, id: TypeId) -> Option<ClassId> {
        match self.get(id) {
            &Type::Instance(class) => Some(class),
            _ => None,
        }
    }

    /// Returns the type of an instance of `class`.
    pub fn instance(&mut self, class: ClassId) -> TypeId {
        self.intern(Type::Instance(class))
    }

    /// Adds the class `name`, derived from `base`, or the root `object` when `base` is
    /// `None`, and returns its id.
    pub fn add_class(&mut self, name: impl Into<String>, base: Option<ClassId>) -> ClassId {
        let id = ClassId(number(self.classes.len()));
        self.classes.push(Class::new(name.into(), base));
        id
    }

    /// Returns the first class added of the name `name`, or `None` when none is.
    #[must_use]
    pub fn class_named(&self, name: &str) -> Option<ClassId> {
        self.classes
            .iter()
            .position(|class| class.name() == name)
            .map(|index| ClassId(number(index)))
    }

    /// Returns the class of `id`.
    #[must_use]
    pub fn class(&self, id: ClassId) -> &Class {
        &self.classes[id.0 as usize]
    }

    /// Adds the method `name` to `class`, with the signature of each overload, in order.
    pub fn add_method(
        &mut self,
        class: ClassId,
        name: impl Into<String>,
        overloads: Vec<Signature>,
    ) {
        self.classes[class.0 as usize].add_method(name.into(), overloads);
    }

    /// Returns the method `name` that an instance of `class` finds: the class that
    /// defines it, `class` or the nearest class it derives from, and its overloads.
    #[must_use]
    pub fn method(&self, class: ClassId, name: &str) -> Option<(ClassId, &[Signature])> {
        let mut current = Some(class);
        while let Some(id) = current {
            let class = self.class(id);
            if let Some(overloads) = class.own_method(name) {
                return Some((id, overloads));
            }
            current = class.base();
        }
        None
    }

    /// Makes an instance of `from` assignable where an instance of `to` is expected, as
    /// ADR-0015 lets an `int` stand for a `float`.
    pub fn add_promotion(&mut self, from: ClassId, to: ClassId) {
        self.promotions.push((from, to));
    }

    /// Returns whether `from` is promoted to `to`.
    pub(crate) fn promotes(&self, from: ClassId, to: ClassId) -> bool {
        self.promotions.contains(&(from, to))
    }
}
