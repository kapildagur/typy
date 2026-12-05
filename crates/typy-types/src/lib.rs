//! The types of TyPy: every value has a class, as in Python, and a type names the classes
//! a value may have. A `TypeTable` holds the classes and the types of a program, interns
//! each type once, and says when a value of one type goes where another is expected.
//!
//! ```
//! use typy_types::{Type, TypeTable};
//!
//! let mut table = TypeTable::new();
//! let object = table.add_class("object", None);
//! let int = table.add_class("int", Some(object));
//! let bool_ = table.add_class("bool", Some(int));
//! let float = table.add_class("float", Some(object));
//! table.add_promotion(int, float);
//! let (int, bool_, float) = (table.instance(int), table.instance(bool_), table.instance(float));
//!
//! assert!(table.is_assignable(bool_, int));
//! assert!(table.is_assignable(bool_, float));
//! assert!(!table.is_assignable(float, int));
//! assert_eq!(table.join(int, float), float);
//! let either = table.union(&[int, float]);
//! assert_eq!(table.display(either), "int | float");
//! assert_eq!(table.get(either), &Type::Union(vec![int, float]));
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod classes;
mod display;
mod ids;
mod relation;
mod signature;
mod types;

#[cfg(test)]
mod tests;

pub use classes::Class;
pub use ids::{ClassId, TypeId};
pub use signature::{Parameter, ParameterKind, Signature};
pub use types::{Type, TypeTable};
