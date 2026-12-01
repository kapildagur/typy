use std::sync::Arc;

use typy_lexer::{Number, Source, Span, Text};

use super::{
    ConstantValue, Expr, ExprConstant, ExprContext, ExprName, ModModule, Pattern, Stmt, StmtExpr,
    TypeParam,
};
use crate::{ParseOptions, parse_module};

#[test]
fn a_tree_holds_its_nodes_and_their_spans() {
    let name = Expr::Name(Arc::new(ExprName {
        id: "x".to_owned(),
        ctx: ExprContext::Load,
        span: Span::new(0, 1),
    }));
    let module = ModModule {
        body: vec![Stmt::Expr(Arc::new(StmtExpr {
            value: Box::new(name.clone()),
            span: Span::new(0, 1),
        }))],
        type_ignores: Vec::new(),
    };
    let Stmt::Expr(statement) = &module.body[0] else {
        panic!("an expression statement");
    };
    assert_eq!(*statement.value, name);
    assert_eq!(module.clone(), module);
}

#[test]
fn a_constant_holds_each_kind_of_value() {
    let values = [
        ConstantValue::None,
        ConstantValue::True,
        ConstantValue::False,
        ConstantValue::Ellipsis,
        ConstantValue::Number(Number::Float(1.5)),
        ConstantValue::Text(Text::from("a")),
        ConstantValue::Bytes(b"a".to_vec()),
    ];
    for (index, value) in values.iter().enumerate() {
        let constant = ExprConstant {
            value: value.clone(),
            kind: None,
            span: Span::new(0, 1),
        };
        assert_eq!(constant.value, *value);
        assert!(
            values
                .iter()
                .enumerate()
                .all(|(other, value)| (other == index) == (value == &constant.value))
        );
    }
}

/// Returns the module of `text`, which is valid Python.
fn parse(text: &str) -> ModModule {
    let source = Source::new(text).expect("a source");
    parse_module(&source, ParseOptions::default())
        .expect("valid Python")
        .into_module()
}

/// Returns the text `span` covers.
fn covered(text: &str, span: Span) -> &str {
    &text[span.start() as usize..span.end() as usize]
}

/// Returns the expression of `text`, a module of one expression statement.
fn expression(text: &str) -> Expr {
    match parse(text).body.into_iter().next() {
        Some(Stmt::Expr(statement)) => (*statement.value).clone(),
        other => panic!("an expression statement in {text:?}, not {other:?}"),
    }
}

#[test]
fn each_statement_spans_its_source() {
    let statements = [
        "def f(): pass",
        "async def f(): pass",
        "class C: pass",
        "return x",
        "del x",
        "x = 1",
        "type T = int",
        "x += 1",
        "x: int",
        "for x in y: pass",
        "async for x in y: pass",
        "while x: pass",
        "if x: pass",
        "with x: pass",
        "async with x: pass",
        "match x:\n    case _: pass",
        "raise x",
        "try: pass\nexcept: pass",
        "try: pass\nexcept* E: pass",
        "assert x",
        "import x",
        "from x import y",
        "global x",
        "nonlocal x",
        "x",
        "pass",
        "break",
        "continue",
    ];
    let text = statements.join("\n") + "\n";
    let spanned: Vec<&str> = parse(&text)
        .body
        .iter()
        .map(|statement| covered(&text, statement.span()))
        .collect();
    assert_eq!(spanned, statements);
}

#[test]
fn each_expression_spans_its_source_without_enclosing_parentheses() {
    for (text, spanned) in [
        ("a and b", "a and b"),
        ("(a := b)", "a := b"),
        ("-a", "-a"),
        ("{a: b}", "{a: b}"),
        ("{a}", "{a}"),
        ("[a for a in b]", "[a for a in b]"),
        ("{a for a in b}", "{a for a in b}"),
        ("{a: b for a in c}", "{a: b for a in c}"),
        ("(a for a in b)", "(a for a in b)"),
        ("await a", "await a"),
        ("(yield from a)", "yield from a"),
        ("a < b", "a < b"),
        ("a[b]", "a[b]"),
    ] {
        assert_eq!(covered(text, expression(text).span()), spanned, "{text:?}");
    }
}

#[test]
fn a_slice_and_a_replacement_field_span_their_source() {
    for (text, spanned) in [
        ("a[b:c]", "b:c"),
        ("f'{a}'", "{a}"),
        ("t'{a}'", "{a}"),
        ("f'{a!r:>3}'", "{a!r:>3}"),
    ] {
        let part = match expression(text) {
            Expr::Subscript(subscript) => (*subscript.slice).clone(),
            Expr::JoinedStr(string) => string.values[0].clone(),
            Expr::TemplateStr(string) => string.values[0].clone(),
            other => panic!("a subscript or a string, not {other:?}"),
        };
        assert_eq!(covered(text, part.span()), spanned, "{text:?}");
    }
}

#[test]
fn each_pattern_spans_its_source() {
    let patterns = ["1", "None", "[a, *b]", "{1: a}", "C()", "1 | 2"];
    let text: String = std::iter::once("match x:\n".to_owned())
        .chain(
            patterns
                .iter()
                .map(|pattern| format!("    case {pattern}: pass\n")),
        )
        .collect();
    let Some(Stmt::Match(statement)) = parse(&text).body.into_iter().next() else {
        panic!("a match statement");
    };
    let spanned: Vec<&str> = statement
        .cases
        .iter()
        .map(|case| covered(&text, case.pattern.span()))
        .collect();
    assert_eq!(spanned, patterns);
    let Pattern::MatchSequence(sequence) = &*statement.cases[2].pattern else {
        panic!("a sequence pattern");
    };
    let starred = &sequence.patterns[1];
    assert!(matches!(starred, Pattern::MatchStar(_)));
    assert_eq!(covered(&text, starred.span()), "*b");
}

#[test]
fn each_type_parameter_spans_its_source() {
    let text = "def f[T, *Ts, **P](): pass\n";
    let Some(Stmt::FunctionDef(definition)) = parse(text).body.into_iter().next() else {
        panic!("a function definition");
    };
    let spanned: Vec<&str> = definition
        .type_params
        .iter()
        .map(|parameter| covered(text, parameter.span()))
        .collect();
    assert_eq!(spanned, ["T", "*Ts", "**P"]);
    assert!(matches!(
        definition.type_params[..],
        [
            TypeParam::TypeVar(_),
            TypeParam::TypeVarTuple(_),
            TypeParam::ParamSpec(_)
        ]
    ));
}
