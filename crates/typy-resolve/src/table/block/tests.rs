use super::{Block, Blocks};
use crate::table::{Flags, TableKind};

#[test]
fn a_new_block_holds_only_what_it_was_made_with() {
    let block = Block::new(TableKind::Function, "f".to_owned(), Some(4));
    assert_eq!(block.kind, TableKind::Function);
    assert_eq!(block.name, "f");
    assert_eq!(block.start, Some(4));
    assert!(!block.nested && !block.method && !block.comp_iter_target);
    assert_eq!(block.comp_iter_expr, 0);
    assert!(block.symbols().is_empty() && block.parameters.is_empty());
    assert!(block.children.is_empty() && block.directives.is_empty());
    assert!(block.mangled_names.is_none());
}

#[test]
fn a_name_keeps_the_place_it_was_first_recorded_at() {
    let mut block = Block::new(TableKind::Module, "top".to_owned(), None);
    block.set_flags("b", Flags::USE);
    block.set_flags("a", Flags::DEF_LOCAL);
    block.set_flags("b", Flags::USE | Flags::DEF_LOCAL);
    assert_eq!(
        block.symbols(),
        [
            ("b".to_owned(), Flags::USE | Flags::DEF_LOCAL),
            ("a".to_owned(), Flags::DEF_LOCAL)
        ]
    );
    assert_eq!(block.flags("a"), Some(Flags::DEF_LOCAL));
    assert_eq!(block.flags("c"), None);
}

#[test]
fn each_block_is_reached_by_the_place_it_was_added_at() {
    let mut blocks = Blocks::default();
    let module = blocks.push(Block::new(TableKind::Module, "top".to_owned(), None));
    let function = blocks.push(Block::new(TableKind::Function, "f".to_owned(), Some(0)));
    blocks[module].children.push(function);
    blocks[function].nested = true;
    assert_eq!(blocks[module].children, [function]);
    assert!(blocks[function].nested);
    assert_eq!(blocks[function].name, "f");
}
