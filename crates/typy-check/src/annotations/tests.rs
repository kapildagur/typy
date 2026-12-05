use typy_lexer::{Source, Span};
use typy_parser::ast::Stmt;
use typy_parser::{ParseOptions, parse_module};
use typy_types::{ClassId, TypeTable};

use super::read;

/// Returns the type the annotation of `x: ANNOTATION` names among `int`, `str` and,
/// with `none`, `NoneType`, written as Python writes it, or the span of the part that
/// names none.
fn annotation(text: &str, none: bool) -> Result<String, Span> {
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let Stmt::AnnAssign(assign) = &parsed.module().body[0] else {
        panic!("an annotated assignment");
    };
    let mut table = TypeTable::new();
    let object = table.add_class("object", None);
    let classes: Vec<(&str, ClassId)> = [("int", true), ("str", true), ("NoneType", none)]
        .into_iter()
        .filter(|&(_, declared)| declared)
        .map(|(name, _)| (name, table.add_class(name, Some(object))))
        .collect();
    let class = |name: &str| {
        classes
            .iter()
            .find(|&&(class, _)| class == name)
            .map(|&(_, id)| id)
    };
    read(&assign.annotation, &mut table, &class)
        .map(|id| table.display(id))
        .map_err(typy_parser::ast::Expr::span)
}

#[test]
fn a_class_none_and_a_union_are_read_as_types() {
    assert_eq!(annotation("x: int\n", true), Ok("int".to_owned()));
    assert_eq!(annotation("x: None\n", true), Ok("None".to_owned()));
    assert_eq!(
        annotation("x: int | str | None\n", true),
        Ok("int | str | None".to_owned())
    );
}

#[test]
fn the_part_that_names_no_type_is_given() {
    assert_eq!(annotation("x: float\n", true), Err(Span::new(3, 8)));
    assert_eq!(annotation("x: None\n", false), Err(Span::new(3, 7)));
    assert_eq!(annotation("x: int | 3\n", true), Err(Span::new(9, 10)));
    assert_eq!(annotation("x: float | int\n", true), Err(Span::new(3, 8)));
    assert_eq!(annotation("x: int + str\n", true), Err(Span::new(3, 12)));
    assert_eq!(annotation("x: list[int]\n", true), Err(Span::new(3, 12)));
}
