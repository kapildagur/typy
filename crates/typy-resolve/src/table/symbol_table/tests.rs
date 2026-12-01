use proptest::prelude::*;

use super::{SymbolTable, Table};
use crate::table::{Flags, Scope, Symbol, TableKind};

fn symbol(name: &str) -> Symbol {
    Symbol::new(name.to_owned(), Flags::USE, Scope::GlobalImplicit)
}

/// A function-like table named `name`, starting at `start`, with `children`.
fn function(name: &str, start: u32, children: Vec<Table>) -> Table {
    Table::new(
        TableKind::Function,
        name.to_owned(),
        Some(start),
        false,
        Vec::new(),
        Vec::new(),
        children,
    )
}

#[test]
fn a_table_gives_back_what_it_was_built_with() {
    let table = Table::new(
        TableKind::Function,
        "f".to_owned(),
        Some(12),
        true,
        vec!["b".to_owned(), "a".to_owned(), ".0".to_owned()],
        vec![symbol("b")],
        vec![function("g", 30, Vec::new())],
    );
    assert_eq!(table.kind(), TableKind::Function);
    assert_eq!(table.name(), "f");
    assert_eq!(table.start(), Some(12));
    assert!(table.is_nested());
    assert_eq!(table.parameters(), ["b", "a", ".0"]);
    assert_eq!(table.children().len(), 1);
    assert_eq!(table.children()[0].name(), "g");
}

#[test]
fn the_symbols_are_sorted_by_code_point_and_found_by_name() {
    let names = ["\u{e9}t\u{e9}", "_C__x", ".0", "b", "__class__", "B", "a"];
    let table = Table::new(
        TableKind::Module,
        "top".to_owned(),
        None,
        false,
        Vec::new(),
        names.iter().map(|name| symbol(name)).collect(),
        Vec::new(),
    );
    let sorted: Vec<&str> = table.symbols().iter().map(Symbol::name).collect();
    assert_eq!(
        sorted,
        [".0", "B", "_C__x", "__class__", "a", "b", "\u{e9}t\u{e9}"]
    );
    for name in names {
        assert_eq!(table.symbol(name).map(Symbol::name), Some(name), "{name:?}");
    }
    assert!(table.symbol("c").is_none());
    assert!(table.symbol("").is_none());
    assert_eq!(table.start(), None);
}

#[test]
fn every_table_comes_before_the_tables_inside_it_in_order() {
    let module = Table::new(
        TableKind::Module,
        "top".to_owned(),
        None,
        false,
        Vec::new(),
        Vec::new(),
        vec![
            function("f", 0, vec![function("g", 10, Vec::new())]),
            function(
                "h",
                20,
                vec![function("i", 30, Vec::new()), function("j", 40, Vec::new())],
            ),
        ],
    );
    let tables = SymbolTable::new(module);
    let order: Vec<&str> = tables.tables().map(Table::name).collect();
    assert_eq!(order, ["top", "f", "g", "h", "i", "j"]);
    assert_eq!(tables.module().name(), "top");
}

proptest! {
    #[test]
    fn every_name_a_table_holds_is_found_and_the_order_is_sorted(
        names in proptest::collection::btree_set("[._a-zA-Z\u{e9}][_a-zA-Z0-9\u{e9}]{0,5}", 0..40)
    ) {
        let table = Table::new(
            TableKind::Class,
            "C".to_owned(),
            Some(0),
            false,
            Vec::new(),
            names.iter().rev().map(|name| symbol(name)).collect(),
            Vec::new(),
        );
        let held: Vec<&str> = table.symbols().iter().map(Symbol::name).collect();
        let expected: Vec<&str> = names.iter().map(String::as_str).collect();
        prop_assert_eq!(held, expected);
        for name in &names {
            prop_assert!(table.symbol(name).is_some());
        }
    }
}
