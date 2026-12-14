//! Tests of the crate root: the public API is exactly the names the design documents. The
//! classes of the built-ins the module tests share are made here.

use crate::ids::{ClassId, TypeId};
use crate::types::TypeTable;

/// The names the crate root exports, which section 3 of the checker's design documents.
const PUBLIC_NAMES: [&str; 4] = [
    "classes::Class",
    "ids::{ClassId, TypeId}",
    "signature::{Parameter, ParameterKind, Signature}",
    "types::{Type, TypeTable}",
];

/// A table with the built-in classes of 0.5 and their promotions, as the checker reads
/// them from the stubs.
pub(crate) struct Builtins {
    pub(crate) table: TypeTable,
    pub(crate) object: ClassId,
    pub(crate) int: ClassId,
    pub(crate) bool_: ClassId,
    pub(crate) float: ClassId,
    pub(crate) complex: ClassId,
    pub(crate) str_: ClassId,
    pub(crate) none: ClassId,
}

impl Builtins {
    /// Returns the type of an instance of `class`.
    pub(crate) fn of(&mut self, class: ClassId) -> TypeId {
        self.table.instance(class)
    }
}

/// Returns the built-in classes: `bool` derives from `int`, every class from `object`,
/// and `int` is promoted to `float` and `complex`, and `float` to `complex`.
pub(crate) fn builtins() -> Builtins {
    let mut table = TypeTable::new();
    let object = table.add_class("object", None);
    let int = table.add_class("int", Some(object));
    let bool_ = table.add_class("bool", Some(int));
    let float = table.add_class("float", Some(object));
    let complex = table.add_class("complex", Some(object));
    let str_ = table.add_class("str", Some(object));
    let none = table.add_class("NoneType", Some(object));
    table.add_promotion(int, float);
    table.add_promotion(int, complex);
    table.add_promotion(float, complex);
    Builtins {
        table,
        object,
        int,
        bool_,
        float,
        complex,
        str_,
        none,
    }
}

/// Returns the names `lib.rs` makes public.
fn exported_names() -> Vec<String> {
    let mut names: Vec<String> = include_str!("lib.rs")
        .lines()
        .filter_map(|line| line.strip_prefix("pub use "))
        .map(|name| name.trim_end_matches(';').to_owned())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn the_public_api_is_the_documented_list_of_names() {
    let mut documented: Vec<String> = PUBLIC_NAMES.iter().map(|&name| name.to_owned()).collect();
    documented.sort_unstable();
    assert_eq!(exported_names(), documented);
}

#[test]
fn a_class_is_found_by_its_name() {
    let mut table = TypeTable::new();
    let object = table.add_class("object", None);
    let int = table.add_class("int", Some(object));
    assert_eq!(table.class_named("int"), Some(int));
    assert_eq!(table.class_named("object"), Some(object));
    assert_eq!(table.class_named("float"), None);
}
