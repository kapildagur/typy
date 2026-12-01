use std::sync::Arc;

use typy_lexer::{Number, Source, Span, Text};

use super::{
    Arguments, Comprehension, ConstantValue, Expr, ExprAttribute, ExprBinOp, ExprCall,
    ExprConstant, ExprContext, ExprDict, ExprFormattedValue, ExprLambda, ExprListComp, ExprName,
    Keyword, ModModule, Operator, Pattern, Stmt, StmtExpr, TypeParam,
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

/// Returns a name, a leaf of the tree.
fn leaf() -> Expr {
    Expr::Name(Arc::new(ExprName {
        id: "a".to_owned(),
        ctx: ExprContext::Load,
        span: Span::new(0, 1),
    }))
}

/// Returns `inner` held by a node of the kind `step` picks, in each place an expression
/// holds another: an operand, an attribute's value, a callee, a keyword's value, a
/// lambda's body and default, a comprehension's element, a dict's value, a format spec.
fn wrapped(inner: Expr, step: usize) -> Expr {
    let span = Span::new(0, 1);
    let boxed = Box::new(inner);
    match step % 9 {
        0 => Expr::BinOp(Arc::new(ExprBinOp {
            left: boxed,
            op: Operator::Add,
            right: Box::new(leaf()),
            span,
        })),
        1 => Expr::Attribute(Arc::new(ExprAttribute {
            value: boxed,
            attr: "b".to_owned(),
            ctx: ExprContext::Load,
            span,
        })),
        2 => Expr::Call(Arc::new(ExprCall {
            func: boxed,
            args: vec![leaf()],
            keywords: Vec::new(),
            span,
        })),
        3 => Expr::Call(Arc::new(ExprCall {
            func: Box::new(leaf()),
            args: Vec::new(),
            keywords: vec![Keyword {
                arg: Some("k".to_owned()),
                value: boxed,
                span,
            }],
            span,
        })),
        4 => Expr::Lambda(Arc::new(ExprLambda {
            args: Box::new(arguments(Vec::new())),
            body: boxed,
            span,
        })),
        5 => Expr::Lambda(Arc::new(ExprLambda {
            args: Box::new(arguments(vec![*boxed])),
            body: Box::new(leaf()),
            span,
        })),
        6 => Expr::ListComp(Arc::new(ExprListComp {
            elt: boxed,
            generators: vec![Comprehension {
                target: Box::new(leaf()),
                iter: Box::new(leaf()),
                ifs: Vec::new(),
                is_async: 0,
            }],
            span,
        })),
        7 => Expr::Dict(Arc::new(ExprDict {
            keys: vec![None],
            values: vec![*boxed],
            span,
        })),
        _ => Expr::FormattedValue(Arc::new(ExprFormattedValue {
            value: Box::new(leaf()),
            conversion: -1,
            format_spec: Some(boxed),
            span,
        })),
    }
}

/// Returns the parameters of a lambda with `defaults`.
fn arguments(defaults: Vec<Expr>) -> Arguments {
    Arguments {
        posonlyargs: Vec::new(),
        args: Vec::new(),
        vararg: None,
        kwonlyargs: Vec::new(),
        kw_defaults: Vec::new(),
        kwarg: None,
        defaults,
    }
}

/// Returns a tree `depth` levels deep, each level a node of the next kind.
fn deep_tree(depth: usize) -> Expr {
    (0..depth).fold(leaf(), wrapped)
}

/// Runs `work` on a thread with a stack of 256 KiB, smaller than any a caller runs on.
fn on_small_stack(work: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(256 << 10)
        .spawn(work)
        .expect("a thread")
        .join()
        .expect("no panic");
}

#[test]
fn a_tree_of_any_depth_drops_on_a_small_stack() {
    let tree = deep_tree(100_000);
    on_small_stack(move || drop(tree));
}

#[test]
fn a_shared_subtree_stays_whole_when_a_tree_that_holds_it_drops() {
    let shared = deep_tree(1_000);
    let first = wrapped(shared.clone(), 0);
    let second = wrapped(shared.clone(), 1);
    drop(shared);
    drop(first);
    assert_eq!(second, wrapped(deep_tree(1_000), 1));
}

#[test]
fn a_subtree_is_an_expression_with_children_that_no_other_tree_holds() {
    let mut unique = deep_tree(1);
    let mut shared = deep_tree(1);
    let copy = shared.clone();
    assert!(unique.is_subtree());
    assert!(!shared.is_subtree());
    assert!(!leaf().is_subtree());
    drop(copy);
    assert!(shared.is_subtree());
}
