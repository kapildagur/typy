use super::Symbol;
use crate::table::{Flags, Scope};

#[test]
fn a_symbol_gives_back_its_name_flags_and_scope() {
    let symbol = Symbol::new(
        "_C__x".to_owned(),
        Flags::DEF_LOCAL | Flags::USE,
        Scope::Cell,
    );
    assert_eq!(symbol.name(), "_C__x");
    assert_eq!(symbol.flags(), Flags::DEF_LOCAL | Flags::USE);
    assert_eq!(symbol.scope(), Scope::Cell);
}
