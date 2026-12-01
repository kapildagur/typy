use std::collections::HashSet;
use std::fmt::Write as _;

use typy_lexer::Span;
use typy_parser::ErrorClass;
use typy_parser::ast::ExprContext;

use super::{FutureFeatures, Visitor};
use crate::table::{Flags, TableKind};

const AT: Span = Span::new(3, 5);

fn names(visitor: &Visitor, id: crate::table::BlockId) -> Vec<(String, Flags)> {
    visitor.blocks[id].symbols().to_vec()
}

/// Returns the message and the span of the error `define` gives.
fn refusal(result: Result<(), typy_parser::SyntaxError>) -> (String, Span) {
    let error = result.expect_err("a refusal");
    assert_eq!(error.class(), ErrorClass::SyntaxError);
    (error.message().to_owned(), error.span())
}

#[test]
fn the_walk_starts_in_the_module_named_top_which_has_no_line() {
    let visitor = Visitor::new(FutureFeatures::default());
    let module = &visitor.blocks[visitor.module()];
    assert_eq!(visitor.current(), visitor.module());
    assert_eq!(module.kind, TableKind::Module);
    assert_eq!(module.name, "top");
    assert_eq!(module.start, None);
    assert!(!module.nested && !module.method);
}

#[test]
fn a_block_is_nested_inside_a_function_like_or_nested_block_and_a_method_in_a_class() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let class = visitor.enter_block("C", TableKind::Class, 0);
    let method = visitor.enter_block("m", TableKind::Function, 10);
    let lambda = visitor.enter_block("<lambda>", TableKind::Function, 20);
    visitor.exit_block();
    visitor.exit_block();
    let annotation = visitor.enter_block("__annotate__", TableKind::Annotation, 30);
    visitor.exit_block();
    visitor.exit_block();
    let function = visitor.enter_block("f", TableKind::Function, 40);
    let inner = visitor.enter_block("D", TableKind::Class, 50);
    let inner_method = visitor.enter_block("n", TableKind::Function, 60);
    for (id, nested, is_method) in [
        (class, false, false),
        (method, false, true),
        (lambda, true, false),
        (annotation, false, false),
        (function, false, false),
        (inner, true, false),
        (inner_method, true, true),
    ] {
        let block = &visitor.blocks[id];
        assert_eq!(block.nested, nested, "{}", block.name);
        assert_eq!(block.method, is_method, "{}", block.name);
    }
}

#[test]
fn children_keep_the_order_they_were_entered_in_and_exit_returns_to_the_parent() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let first = visitor.enter_block("f", TableKind::Function, 0);
    visitor.exit_block();
    let second = visitor.enter_block("g", TableKind::Function, 9);
    assert_eq!(visitor.current(), second);
    visitor.exit_block();
    visitor.exit_block();
    assert_eq!(visitor.current(), visitor.module());
    assert_eq!(visitor.blocks[visitor.module()].children, [first, second]);
    assert_eq!(visitor.blocks[second].start, Some(9));
}

#[test]
fn annotation_type_alias_and_type_variable_blocks_read_an_implicit_format() {
    for kind in [
        TableKind::Annotation,
        TableKind::TypeAlias,
        TableKind::TypeVariable,
    ] {
        let mut visitor = Visitor::new(FutureFeatures::default());
        let id = visitor.enter_block("b", kind, 0);
        assert_eq!(
            names(&visitor, id),
            [(".format".to_owned(), Flags::DEF_PARAM | Flags::USE)]
        );
        assert_eq!(visitor.blocks[id].parameters, [".format"]);
    }
    let mut visitor = Visitor::new(FutureFeatures::default());
    let function = visitor.enter_block("f", TableKind::Function, 0);
    assert_eq!(names(&visitor, function), []);
}

#[test]
fn under_future_annotations_an_annotation_block_is_entered_but_left_out_of_the_tree() {
    let mut visitor = Visitor::new(FutureFeatures {
        annotations: true,
        location: None,
    });
    let annotation = visitor.enter_block("__annotate__", TableKind::Annotation, 0);
    assert_eq!(visitor.current(), annotation);
    assert_eq!(visitor.blocks[annotation].parameters, [".format"]);
    visitor.exit_block();
    let function = visitor.enter_block("f", TableKind::Function, 0);
    assert_eq!(visitor.blocks[visitor.module()].children, [function]);
}

#[test]
fn a_block_entered_again_is_not_added_twice() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let annotation = visitor.enter_block("__annotate__", TableKind::Annotation, 0);
    visitor.exit_block();
    visitor.enter_existing_block(annotation, false);
    assert_eq!(visitor.current(), annotation);
    visitor.exit_block();
    assert_eq!(visitor.blocks[visitor.module()].children, [annotation]);
}

#[test]
fn a_block_takes_the_comprehension_depth_and_but_a_class_the_names_to_mangle() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let parameters = visitor.enter_block("C", TableKind::TypeParameters, 0);
    visitor.blocks[parameters].comp_iter_expr = 2;
    visitor.blocks[parameters].mangled_names = Some(HashSet::from(["__T".to_owned()]));
    let variable = visitor.enter_block("__T", TableKind::TypeVariable, 1);
    visitor.exit_block();
    let class = visitor.enter_block("C", TableKind::Class, 2);
    assert_eq!(visitor.blocks[variable].comp_iter_expr, 2);
    assert_eq!(
        visitor.blocks[variable].mangled_names,
        Some(HashSet::from(["__T".to_owned()]))
    );
    assert_eq!(visitor.blocks[class].comp_iter_expr, 2);
    assert_eq!(visitor.blocks[class].mangled_names, None);
}

#[test]
fn flags_of_a_name_join_and_names_keep_the_order_they_were_first_seen_in() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let module = visitor.module();
    for (name, flags) in [
        ("b", Flags::USE),
        ("a", Flags::DEF_LOCAL),
        ("b", Flags::DEF_LOCAL),
    ] {
        visitor.add_def(name, flags, AT).expect("a definition");
    }
    assert_eq!(
        names(&visitor, module),
        [
            ("b".to_owned(), Flags::USE | Flags::DEF_LOCAL),
            ("a".to_owned(), Flags::DEF_LOCAL)
        ]
    );
    assert_eq!(visitor.lookup("b"), Flags::USE | Flags::DEF_LOCAL);
    assert_eq!(visitor.lookup("c"), Flags::empty());
}

#[test]
fn a_parameter_joins_the_parameters_once_however_often_it_is_read() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let function = visitor.enter_block("f", TableKind::Function, 0);
    for (name, flags) in [
        ("b", Flags::DEF_PARAM),
        ("a", Flags::DEF_PARAM),
        ("b", Flags::USE),
        ("b", Flags::DEF_LOCAL),
    ] {
        visitor.add_def(name, flags, AT).expect("a definition");
    }
    assert_eq!(visitor.blocks[function].parameters, ["b", "a"]);
    assert_eq!(
        visitor.blocks[function].flags("b"),
        Some(Flags::DEF_PARAM | Flags::USE | Flags::DEF_LOCAL)
    );
}

#[test]
fn global_marks_the_name_in_the_module_too_with_what_it_has_there() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    visitor.add_def("x", Flags::USE, AT).expect("a use");
    visitor.enter_block("f", TableKind::Function, 0);
    visitor
        .add_def("x", Flags::DEF_GLOBAL, AT)
        .expect("a declaration");
    visitor
        .add_def("y", Flags::DEF_GLOBAL, AT)
        .expect("a declaration");
    let module = visitor.module();
    assert_eq!(
        names(&visitor, module),
        [
            ("x".to_owned(), Flags::USE | Flags::DEF_GLOBAL),
            ("y".to_owned(), Flags::DEF_GLOBAL)
        ]
    );
}

#[test]
fn names_are_mangled_in_a_class_but_in_a_block_that_mangles_only_its_type_parameters() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    visitor.private = Some("C".to_owned());
    let class = visitor.enter_block("C", TableKind::Class, 0);
    visitor
        .add_def("__x", Flags::DEF_LOCAL, AT)
        .expect("a store");
    visitor.add_def("__x__", Flags::USE, AT).expect("a load");
    assert_eq!(
        names(&visitor, class),
        [
            ("_C__x".to_owned(), Flags::DEF_LOCAL),
            ("__x__".to_owned(), Flags::USE)
        ]
    );
    assert_eq!(visitor.lookup("__x"), Flags::DEF_LOCAL);
    visitor.exit_block();
    let parameters = visitor.enter_block("C", TableKind::TypeParameters, 0);
    visitor.blocks[parameters].mangled_names = Some(HashSet::new());
    visitor
        .add_def("__T", Flags::DEF_TYPE_PARAM | Flags::DEF_LOCAL, AT)
        .expect("a type parameter");
    visitor.add_def("__Base", Flags::USE, AT).expect("a load");
    assert_eq!(
        names(&visitor, parameters),
        [
            ("_C__T".to_owned(), Flags::DEF_TYPE_PARAM | Flags::DEF_LOCAL),
            ("__Base".to_owned(), Flags::USE)
        ]
    );
    assert_eq!(
        visitor.lookup_in(class, "__x"),
        Flags::DEF_LOCAL,
        "a block is looked up with its own names to mangle"
    );
}

#[test]
fn a_second_parameter_or_type_parameter_of_a_name_is_refused_by_the_name_as_written() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    visitor.enter_block("f", TableKind::Function, 0);
    visitor
        .add_def("a", Flags::DEF_PARAM, AT)
        .expect("a parameter");
    assert_eq!(
        refusal(visitor.add_def("a", Flags::DEF_PARAM, Span::new(9, 10))),
        (
            "duplicate parameter 'a' in function definition".to_owned(),
            Span::new(9, 10)
        )
    );
    visitor.private = Some("C".to_owned());
    visitor
        .add_def("__b", Flags::DEF_PARAM, AT)
        .expect("a parameter");
    assert_eq!(
        refusal(visitor.add_def("_C__b", Flags::DEF_PARAM, AT)).0,
        "duplicate parameter '_C__b' in function definition"
    );
    visitor
        .add_def("T", Flags::DEF_TYPE_PARAM, AT)
        .expect("a type parameter");
    assert_eq!(
        refusal(visitor.add_def("T", Flags::DEF_TYPE_PARAM, AT)).0,
        "duplicate type parameter 'T'"
    );
}

#[test]
fn an_iteration_variable_is_marked_and_may_not_name_a_walrus_target() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let comprehension = visitor.enter_block("<listcomp>", TableKind::Function, 0);
    visitor
        .add_def("j", Flags::DEF_NONLOCAL, AT)
        .expect("a walrus target");
    visitor.blocks[comprehension].comp_iter_target = true;
    visitor
        .add_def("i", Flags::DEF_LOCAL, AT)
        .expect("a target");
    assert_eq!(
        visitor.blocks[comprehension].flags("i"),
        Some(Flags::DEF_LOCAL | Flags::DEF_COMP_ITER)
    );
    assert_eq!(
        refusal(visitor.add_def("j", Flags::DEF_LOCAL, AT)).0,
        "comprehension inner loop cannot rebind assignment expression target 'j'"
    );
}

#[test]
fn a_binding_or_deletion_of_debug_is_refused_and_a_load_or_declaration_is_not() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    for flags in [Flags::DEF_LOCAL, Flags::DEF_PARAM, Flags::DEF_IMPORT] {
        assert_eq!(
            refusal(visitor.add_def("__debug__", flags, AT)),
            ("cannot assign to __debug__".to_owned(), AT)
        );
    }
    assert_eq!(
        refusal(visitor.add_def_ctx("__debug__", Flags::DEF_LOCAL, AT, ExprContext::Del)).0,
        "cannot delete __debug__"
    );
    visitor
        .add_def("__debug__", Flags::USE, AT)
        .expect("a load");
    visitor
        .add_def("__debug__", Flags::DEF_GLOBAL, AT)
        .expect("a declaration");
    visitor
        .add_def_ctx("__debug__", Flags::DEF_LOCAL, AT, ExprContext::Load)
        .expect("a binding read as a load");
}

#[test]
fn a_directive_records_the_name_mangled_and_its_place() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    visitor.private = Some("C".to_owned());
    let function = visitor.enter_block("f", TableKind::Function, 0);
    visitor.record_directive("__g", Span::new(4, 14));
    let directive = &visitor.blocks[function].directives[0];
    assert_eq!(directive.name, "_C__g");
    assert_eq!(directive.span, Span::new(4, 14));
}

#[test]
fn leaving_the_module_keeps_the_walk_in_it() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    visitor.exit_block();
    assert_eq!(visitor.current(), visitor.module());
}

#[test]
fn a_parameter_or_type_parameter_of_a_name_seen_otherwise_joins_its_flags() {
    let mut visitor = Visitor::new(FutureFeatures::default());
    let function = visitor.enter_block("f", TableKind::Function, 0);
    visitor.add_def("a", Flags::USE, AT).expect("a load");
    visitor
        .add_def("a", Flags::DEF_PARAM, AT)
        .expect("a parameter");
    visitor.add_def("T", Flags::USE, AT).expect("a load");
    visitor
        .add_def("T", Flags::DEF_TYPE_PARAM, AT)
        .expect("a type parameter");
    assert_eq!(
        visitor.blocks[function].flags("a"),
        Some(Flags::USE | Flags::DEF_PARAM)
    );
    assert_eq!(
        visitor.blocks[function].flags("T"),
        Some(Flags::USE | Flags::DEF_TYPE_PARAM)
    );
    assert_eq!(visitor.blocks[function].parameters, ["a"]);
}

mod comprehensions;
mod declarations;
mod depth;
mod placement;
mod propagation;
mod walk;

/// Returns the dump of the blocks the first pass records for `text`, as the oracle dumps
/// CPython's tables, without scopes, or the first pass's error.
fn first_pass(text: &str) -> Result<String, typy_parser::SyntaxError> {
    let source = typy_lexer::Source::new(text).expect("a source");
    let parsed = typy_parser::parse_module(&source, typy_parser::ParseOptions::default())
        .expect("valid Python");
    let visitor = super::visit_module(parsed.module())?;
    let lines = typy_lexer::LineIndex::new(text);
    let mut out = String::new();
    dump_block(&visitor, visitor.module(), 0, text, &lines, &mut out);
    Ok(out)
}

/// Writes a block, its names sorted, and the blocks inside it.
fn dump_block(
    visitor: &Visitor,
    id: crate::table::BlockId,
    depth: usize,
    text: &str,
    lines: &typy_lexer::LineIndex,
    out: &mut String,
) {
    let block = &visitor.blocks[id];
    let line = block
        .start
        .map_or(0, |start| lines.position(text, start).line);
    let indent = "  ".repeat(depth);
    let _ = write!(
        out,
        "{indent}{} {} @{line}",
        block.kind.name(),
        quoted(&block.name)
    );
    if block.nested {
        out.push_str(" nested");
    }
    if !block.parameters.is_empty() {
        let parameters: Vec<String> = block.parameters.iter().map(|name| quoted(name)).collect();
        let _ = write!(out, " params({})", parameters.join(","));
    }
    out.push('\n');
    let mut symbols = block.symbols().to_vec();
    symbols.sort_by(|left, right| left.0.cmp(&right.0));
    for (name, flags) in symbols {
        let _ = writeln!(out, "{indent}  {} {flags}", quoted(&name));
    }
    for &child in &block.children {
        dump_block(visitor, child, depth + 1, text, lines, out);
    }
}

/// Returns `name` quoted as the oracle quotes it: each character outside printable ASCII, a
/// quote and a backslash as `\u{hex}`.
fn quoted(name: &str) -> String {
    let escaped: String = name
        .chars()
        .map(|character| {
            if (' '..='~').contains(&character) && character != '\'' && character != '\\' {
                character.to_string()
            } else {
                format!("\\u{{{:x}}}", u32::from(character))
            }
        })
        .collect();
    format!("'{escaped}'")
}

/// Returns the message of the error the first pass raises for `text`, and its place as
/// CPython gives an error after parsing: line, offset, end line and end offset, the
/// offsets counted in bytes from 1.
fn first_pass_error(text: &str) -> (String, [i64; 4]) {
    let error = first_pass(text).expect_err("a refusal");
    let lines = typy_lexer::LineIndex::new(text);
    let at = |offset: u32| {
        let line = lines.position(text, offset).line;
        let line_start = text[..offset as usize]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        (
            i64::from(line),
            i64::try_from(offset as usize - line_start + 1).expect("a column"),
        )
    };
    let (line, offset) = at(error.span().start());
    let (end_line, end_offset) = at(error.span().end());
    (
        error.message().to_owned(),
        [line, offset, end_line, end_offset],
    )
}

#[test]
fn a_name_expression_gives_its_identifier_and_another_expression_none() {
    use std::sync::Arc;
    use typy_parser::ast;
    let name = ast::Expr::Name(Arc::new(ast::ExprName {
        id: "x".to_owned(),
        ctx: ast::ExprContext::Load,
        span: AT,
    }));
    let constant = ast::Expr::Constant(Arc::new(ast::ExprConstant {
        value: ast::ConstantValue::None,
        kind: None,
        span: AT,
    }));
    assert_eq!(super::name_of(&name), "x");
    assert_eq!(super::name_of(&constant), "");
}
