use typy_lexer::{CommentKind, Source, Span, Text, Token, TokenKind, tokenize};

use super::{
    KeywordOrStarred, NameDefaultPair, SlashWithDefault, StarEtc, TargetsType, call_arguments,
    check_legacy_stmt, class_def_decorators, collect_call_seqs, expression_name,
    function_def_decorators, get_last_comprehension_item, join_names_with_dot, make_arguments,
    seq_count_dots, set_expr_context, span_between, tokens_are_adjacent,
};
use crate::ast::{self, ExprContext};
use crate::engine::Parser;
use crate::errors::ErrorClass;
use crate::tokens::grammar_tokens;
use crate::{ParseOptions, parse_module};

/// Returns the expression of `text`, a module of one expression statement.
fn expression(text: &str) -> ast::Expr {
    let source = Source::new(text).expect("a source");
    let module = parse_module(&source, ParseOptions::default())
        .expect("valid Python")
        .into_module();
    match module.body.into_iter().next() {
        Some(ast::Stmt::Expr(statement)) => (*statement.value).clone(),
        other => panic!("an expression statement in {text:?}, not {other:?}"),
    }
}

/// Returns a parser of `text` for calling helpers on: it reads no grammar.
fn reader(text: &str) -> Parser<'_, ()> {
    let source = Source::new(text).expect("a source");
    Parser::new(
        text,
        grammar_tokens(text, tokenize(&source).tokens(), false),
    )
}

/// Returns a parser of `text` that keeps its type comments, for calling helpers on.
fn typed_reader(text: &str) -> Parser<'_, ()> {
    let source = Source::new(text).expect("a source");
    Parser::new(text, grammar_tokens(text, tokenize(&source).tokens(), true))
}

/// Returns the first statement of `text`.
fn statement(text: &str) -> ast::Stmt {
    let source = Source::new(text).expect("a source");
    let module = parse_module(&source, ParseOptions::default())
        .expect("valid Python")
        .into_module();
    module.body.into_iter().next().expect("a statement")
}

/// Returns a name to load, placed at `span`.
fn name(id: &str, span: Span) -> ast::Expr {
    ast::Expr::Name(std::sync::Arc::new(ast::ExprName {
        id: id.to_owned(),
        ctx: ExprContext::Load,
        span,
    }))
}

/// Returns a parameter named `name`, without annotation or type comment.
fn parameter(name: &str) -> ast::Arg {
    ast::Arg {
        arg: name.to_owned(),
        annotation: None,
        type_comment: None,
        span: Span::empty(0),
    }
}

/// Returns the names of `parameters`.
fn parameter_names(parameters: &[ast::Arg]) -> Vec<&str> {
    parameters
        .iter()
        .map(|parameter| parameter.arg.as_str())
        .collect()
}

#[test]
fn each_expression_is_named_by_the_word_cpython_s_errors_use() {
    for (text, name) in [
        ("a.b", "attribute"),
        ("a[b]", "subscript"),
        ("*a", "starred"),
        ("a", "name"),
        ("[a]", "list"),
        ("(a,)", "tuple"),
        ("lambda: a", "lambda"),
        ("a()", "function call"),
        ("a and b", "expression"),
        ("a + b", "expression"),
        ("-a", "expression"),
        ("(a for a in b)", "generator expression"),
        ("(yield)", "yield expression"),
        ("(yield from a)", "yield expression"),
        ("await a", "await expression"),
        ("[a for a in b]", "list comprehension"),
        ("{a for a in b}", "set comprehension"),
        ("{a: a for a in b}", "dict comprehension"),
        ("{a: b}", "dict literal"),
        ("{a}", "set display"),
        ("f'{a}'", "f-string expression"),
        ("t'{a}'", "t-string expression"),
        ("None", "None"),
        ("False", "False"),
        ("True", "True"),
        ("...", "ellipsis"),
        ("1", "literal"),
        ("'a'", "literal"),
        ("a < b", "comparison"),
        ("a if b else c", "conditional expression"),
        ("(a := b)", "named expression"),
    ] {
        assert_eq!(expression_name(&expression(text)), name, "{text:?}");
    }
}

#[test]
fn a_replacement_field_is_named_by_the_word_for_its_string() {
    for (text, name) in [
        ("f'{a}'", "f-string expression"),
        ("t'{a}'", "t-string expression"),
    ] {
        let field = match expression(text) {
            ast::Expr::JoinedStr(string) => string.values[0].clone(),
            ast::Expr::TemplateStr(string) => string.values[0].clone(),
            other => panic!("a string, not {other:?}"),
        };
        assert_eq!(expression_name(&field), name, "{text:?}");
    }
}

#[test]
fn a_comparison_can_be_neither_assigned_to_nor_deleted() {
    for (targets_type, message) in [
        (TargetsType::Star, "cannot assign to comparison"),
        (TargetsType::Del, "cannot delete comparison"),
    ] {
        let text = "a < b";
        let mut parser = reader(text);
        let target = expression(text);
        assert!(
            parser
                .raise_invalid_target::<()>(targets_type, &target)
                .is_none()
        );
        let raised = parser.take_raised().expect("an error");
        assert_eq!(
            (raised.message.as_str(), raised.span),
            (message, Span::new(0, 5))
        );
    }
}

#[test]
fn a_list_target_gives_its_context_to_its_elements() {
    let ast::Expr::List(list) = set_expr_context(expression("[a, b]"), ExprContext::Store) else {
        panic!("a list");
    };
    assert_eq!(list.ctx, ExprContext::Store);
    assert!(
        list.elts.iter().all(
            |element| matches!(element, ast::Expr::Name(name) if name.ctx == ExprContext::Store)
        )
    );
}

#[test]
fn a_starred_target_gives_its_context_to_its_value() {
    let ast::Expr::Starred(starred) = set_expr_context(expression("*a"), ExprContext::Store) else {
        panic!("a starred expression");
    };
    assert_eq!(starred.ctx, ExprContext::Store);
    assert!(matches!(&*starred.value, ast::Expr::Name(name) if name.ctx == ExprContext::Store));
}

#[test]
fn an_expression_that_is_no_target_keeps_its_context() {
    let call = expression("a(b)");
    assert_eq!(set_expr_context(call.clone(), ExprContext::Store), call);
}

#[test]
fn a_nested_target_gives_its_context_to_its_elements_but_not_to_what_they_read() {
    let ast::Expr::Tuple(tuple) =
        set_expr_context(expression("(a, [b.c, *d[e]])"), ExprContext::Del)
    else {
        panic!("a tuple");
    };
    assert_eq!(tuple.ctx, ExprContext::Del);
    let [ast::Expr::Name(a), ast::Expr::List(list)] = tuple.elts.as_slice() else {
        panic!("a name and a list: {tuple:?}");
    };
    assert_eq!((a.ctx, list.ctx), (ExprContext::Del, ExprContext::Del));
    let [ast::Expr::Attribute(attribute), ast::Expr::Starred(starred)] = list.elts.as_slice()
    else {
        panic!("an attribute and a starred expression: {list:?}");
    };
    let ast::Expr::Subscript(subscript) = &*starred.value else {
        panic!("a subscript: {starred:?}");
    };
    assert_eq!(
        (attribute.ctx, starred.ctx, subscript.ctx),
        (ExprContext::Del, ExprContext::Del, ExprContext::Del)
    );
    for read in [&*attribute.value, &*subscript.value, &*subscript.slice] {
        assert!(matches!(read, ast::Expr::Name(name) if name.ctx == ExprContext::Load));
    }
}

#[test]
fn a_target_leaves_another_copy_of_its_expression_as_it_was() {
    let loaded = expression("a, [b, *c]");
    let stored = set_expr_context(loaded.clone(), ExprContext::Store);
    assert_eq!(loaded, expression("a, [b, *c]"));
    assert_ne!(stored, loaded);
}

#[test]
fn a_name_is_refused_where_a_complex_literal_needs_a_number() {
    for (imaginary, message) in [
        (false, "real number required in complex literal"),
        (true, "imaginary number required in complex literal"),
    ] {
        let mut parser = reader("a");
        let name = expression("a");
        let number = if imaginary {
            parser.ensure_imaginary(name)
        } else {
            parser.ensure_real(name)
        };
        assert!(number.is_none());
        let raised = parser.take_raised().expect("an error");
        assert_eq!(
            (raised.message.as_str(), raised.span),
            (message, Span::new(0, 1))
        );
    }
}

#[test]
fn a_decimal_integer_is_refused_past_cpython_s_limit_of_4300_digits() {
    let longest = "1".repeat(4300);
    assert!(reader(&longest).number_token().is_some());
    let too_long = "1".repeat(4301);
    let mut parser = reader(&too_long);
    assert!(parser.number_token().is_none());
    let raised = parser.take_raised().expect("an error");
    assert_eq!(raised.class, ErrorClass::SyntaxError);
    assert_eq!(
        raised.message,
        "Exceeds the limit (4300 digits) for integer string conversion: value has 4301 digits; \
         use sys.set_int_max_str_digits() to increase the limit - Consider hexadecimal for huge \
         integer literals to avoid decimal conversion limits."
    );
}

#[test]
fn only_a_nonzero_decimal_integer_s_digits_count_toward_the_limit() {
    for (text, refused) in [
        ("0".repeat(4301), false),
        (format!("{}1", "1_".repeat(4299)), false),
        (format!("{}1", "1_".repeat(4300)), true),
        (format!("{}.0", "1".repeat(4301)), false),
        (format!("{}j", "1".repeat(4301)), false),
        (format!("0x{}", "f".repeat(4301)), false),
    ] {
        let mut parser = reader(&text);
        assert_eq!(parser.number_token().is_none(), refused, "{text:.12}");
        assert_eq!(parser.take_raised().is_some(), refused, "{text:.12}");
    }
}

#[test]
fn a_name_is_read_in_nfkc_and_placed_at_its_token() {
    let text = "\u{fb01}le";
    assert_eq!(
        reader(text).name_token(),
        Some(name("file", Span::new(0, 5)))
    );
}

#[test]
fn a_soft_keyword_is_read_by_its_text_as_written() {
    for (text, read) in [
        ("match", true),
        ("_", true),
        ("lazy", true),
        ("matches", false),
        ("\u{ff4d}atch", false),
    ] {
        assert_eq!(
            reader(text).soft_keyword_token().is_some(),
            read,
            "{text:?}"
        );
    }
}

#[test]
fn a_type_comment_is_its_text_after_type() {
    let parser = typed_reader("x = 1  # type: list[int]  \n");
    let comment = parser
        .tokens()
        .iter()
        .copied()
        .find(|token| token.kind() == TokenKind::Comment(CommentKind::Type));
    assert_eq!(
        parser.new_type_comment(comment).as_deref(),
        Some("list[int]  ")
    );
    assert_eq!(parser.new_type_comment(None), None);
}

#[test]
fn only_print_and_exec_are_statements_of_python_2() {
    for (text, legacy) in [
        ("print", true),
        ("exec", true),
        ("\u{ff50}rint", true),
        ("printf", false),
        ("print.x", false),
    ] {
        assert_eq!(check_legacy_stmt(&expression(text)), legacy, "{text:?}");
    }
}

#[test]
fn a_dotted_name_spans_from_its_first_name_to_its_last() {
    let joined = join_names_with_dot(name("a", Span::new(7, 8)), name("b", Span::new(11, 12)));
    assert_eq!(joined, name("a.b", Span::new(7, 12)));
}

#[test]
fn each_dot_counts_one_level_and_each_ellipsis_three() {
    let parser = reader(". ... . ...");
    let dots = &parser.tokens()[..4];
    assert_eq!(seq_count_dots(dots), 8);
    assert_eq!(seq_count_dots(&[]), 0);
}

/// Returns what `parser` makes of a `from` import of `module`, each of `names` imported
/// as `b`.
fn from_import(
    parser: &mut Parser<'_, ()>,
    dots: &[Token],
    module: &str,
    names: &[&str],
    lazy: Option<Token>,
) -> Option<ast::Stmt> {
    let names = names
        .iter()
        .map(|&name| ast::Alias {
            name: name.to_owned(),
            asname: Some("b".to_owned()),
            span: Span::empty(0),
        })
        .collect();
    parser.checked_from_import(
        dots,
        name(module, Span::empty(0)),
        names,
        lazy,
        Span::empty(0),
    )
}

#[test]
fn lazy_from_future_is_refused_at_lazy() {
    let mut parser = reader("lazy from __future__ import annotations\n");
    let lazy = parser.tokens()[0];
    let import = from_import(&mut parser, &[], "__future__", &["annotations"], Some(lazy));
    assert!(import.is_none());
    let raised = parser.take_raised().expect("an error");
    assert_eq!(
        (raised.message.as_str(), raised.span),
        (
            "lazy from __future__ import is not allowed",
            Span::new(0, 4)
        )
    );
}

#[test]
fn a_relative_import_of_a_module_named_future_is_no_future_import() {
    let mut parser = reader("lazy from .__future__ import barry_as_FLUFL\n");
    let (lazy, dot) = (parser.tokens()[0], parser.tokens()[2]);
    let import = from_import(
        &mut parser,
        &[dot],
        "__future__",
        &["barry_as_FLUFL"],
        Some(lazy),
    );
    let Some(ast::Stmt::ImportFrom(import)) = import else {
        panic!("an import");
    };
    assert_eq!((import.level, import.is_lazy), (Some(1), Some(1)));
    assert!(!parser.barry_as_bdfl);
    assert!(parser.take_raised().is_none());
}

#[test]
fn importing_barry_as_flufl_from_future_makes_not_equal_an_error() {
    let mut parser = reader("1 <> 2 != 3\n");
    let not_equal = parser.tokens()[4];
    let diamond = Token::new(
        TokenKind::Operator(typy_lexer::Operator::NotEqual),
        Span::new(2, 4),
    );
    assert!(!parser.check_barry_as_flufl(not_equal));
    assert!(from_import(&mut parser, &[], "__future__", &["barry_as_FLUFL"], None).is_some());
    assert!(!parser.check_barry_as_flufl(diamond));
    assert!(parser.check_barry_as_flufl(not_equal));
    let raised = parser.take_raised().expect("an error");
    assert_eq!(
        raised.message,
        "with Barry as BDFL, use '<>' instead of '!='"
    );
}

#[test]
fn parameters_before_a_slash_are_positional_only_and_their_defaults_come_first() {
    let pair = |name: &str, value: Option<&str>| NameDefaultPair {
        arg: parameter(name),
        value: value.map(|value| self::name(value, Span::empty(0))),
    };
    let arguments = make_arguments(
        None,
        Some(SlashWithDefault {
            plain_names: vec![parameter("a")],
            names_with_defaults: vec![pair("b", Some("one"))],
        }),
        None,
        Some(vec![pair("c", Some("two"))]),
        Some(StarEtc {
            vararg: Some(parameter("d")),
            kwonlyargs: vec![pair("e", None), pair("f", Some("three"))],
            kwarg: Some(parameter("g")),
        }),
    );
    assert_eq!(parameter_names(&arguments.posonlyargs), ["a", "b"]);
    assert_eq!(parameter_names(&arguments.args), ["c"]);
    assert_eq!(
        arguments.defaults,
        [name("one", Span::empty(0)), name("two", Span::empty(0))]
    );
    assert_eq!(arguments.vararg.as_deref(), Some(&parameter("d")));
    assert_eq!(parameter_names(&arguments.kwonlyargs), ["e", "f"]);
    assert_eq!(
        arguments.kw_defaults,
        [None, Some(name("three", Span::empty(0)))]
    );
    assert_eq!(arguments.kwarg.as_deref(), Some(&parameter("g")));
}

#[test]
fn parameters_after_a_slash_without_defaults_are_positional() {
    let arguments = make_arguments(
        Some(vec![parameter("a")]),
        None,
        Some(vec![parameter("b")]),
        Some(vec![NameDefaultPair {
            arg: parameter("c"),
            value: Some(name("one", Span::empty(0))),
        }]),
        None,
    );
    assert_eq!(parameter_names(&arguments.posonlyargs), ["a"]);
    assert_eq!(parameter_names(&arguments.args), ["b", "c"]);
    assert_eq!(arguments.defaults, [name("one", Span::empty(0))]);
    assert!(arguments.vararg.is_none() && arguments.kwarg.is_none());
    assert!(arguments.kwonlyargs.is_empty() && arguments.kw_defaults.is_empty());
}

#[test]
fn a_parameter_takes_the_type_comment_written_after_it() {
    let parser = typed_reader("def f(a,  # type: int\n): pass\n");
    let comment = parser
        .tokens()
        .iter()
        .copied()
        .find(|token| token.kind() == TokenKind::Comment(CommentKind::Type));
    let pair = parser.name_default_pair(parameter("a"), None, comment);
    assert_eq!(pair.arg.type_comment.as_deref(), Some("int"));
    let commented = pair.arg.clone();
    assert_eq!(parser.add_type_comment_to_arg(commented, None), pair.arg);
}

#[test]
fn starred_arguments_among_keywords_follow_the_positional_ones_in_order() {
    let keyword = |arg: Option<&str>, value: &str| {
        KeywordOrStarred::Keyword(ast::Keyword {
            arg: arg.map(str::to_owned),
            value: Box::new(expression(value)),
            span: Span::empty(0),
        })
    };
    let call = collect_call_seqs(
        vec![expression("p")],
        Some(vec![
            keyword(Some("k"), "v"),
            KeywordOrStarred::Starred(expression("*s")),
            keyword(None, "d"),
            KeywordOrStarred::Starred(expression("*t")),
        ]),
        Span::new(0, 9),
    );
    let (args, keywords) = call_arguments(Some(call));
    assert_eq!(args, [expression("p"), expression("*s"), expression("*t")]);
    let names: Vec<Option<&str>> = keywords
        .iter()
        .map(|keyword| keyword.arg.as_deref())
        .collect();
    assert_eq!(names, [Some("k"), None]);
}

#[test]
fn a_call_without_keyword_arguments_carries_its_positional_ones_alone() {
    let call = collect_call_seqs(vec![expression("p")], None, Span::new(0, 1));
    assert_eq!(
        call_arguments(Some(call)),
        (vec![expression("p")], Vec::new())
    );
    assert_eq!(call_arguments(None), (Vec::new(), Vec::new()));
}

#[test]
fn decorators_join_a_definition_whose_place_stays_its_own() {
    let decorators = vec![expression("a"), expression("b.c(d)")];
    for text in ["def f(): pass\n", "async def f(): pass\n"] {
        let definition = statement(text);
        let decorated = function_def_decorators(decorators.clone(), definition.clone());
        let decorator_list = match &decorated {
            ast::Stmt::FunctionDef(function) => &function.decorator_list,
            ast::Stmt::AsyncFunctionDef(function) => &function.decorator_list,
            other => panic!("a function: {other:?}"),
        };
        assert_eq!(decorator_list, &decorators, "{text:?}");
        assert_eq!(decorated.span(), definition.span(), "{text:?}");
    }
    let class = statement("class C: pass\n");
    let ast::Stmt::ClassDef(decorated) = class_def_decorators(decorators.clone(), class.clone())
    else {
        panic!("a class");
    };
    assert_eq!(decorated.decorator_list, decorators);
    assert_eq!(decorated.span, class.span());
}

#[test]
fn tokens_are_adjacent_only_when_the_second_starts_where_the_first_ends() {
    let parser = reader("<> < >");
    let tokens = parser.tokens();
    assert!(tokens_are_adjacent(&tokens[0], &tokens[1]));
    assert!(!tokens_are_adjacent(&tokens[2], &tokens[3]));
}

#[test]
fn a_span_between_ends_no_earlier_than_it_starts() {
    let first = name("a", Span::new(5, 6));
    let last = name("b", Span::new(1, 2));
    assert_eq!(span_between(&last, &first), Span::new(1, 6));
    assert_eq!(span_between(&first, &last), Span::empty(5));
}

#[test]
fn an_error_about_a_comprehension_ends_at_its_last_condition_or_else_its_iterable() {
    for (text, last) in [("[a for a in b if c if d]", "d"), ("[a for a in b]", "b")] {
        let ast::Expr::ListComp(comprehension) = expression(text) else {
            panic!("a list comprehension: {text:?}");
        };
        let item = get_last_comprehension_item(&comprehension.generators[0]);
        assert!(
            matches!(item, ast::Expr::Name(name) if name.id == last),
            "{text:?}"
        );
    }
}

#[test]
fn an_interpolation_keeps_the_text_of_its_expression_as_cpython_does() {
    for (text, written) in [
        ("t'{\"it's\"}'", "\"it's\""),
        ("t'''{\"it's\" # note\n}'''", "\"it's\" \n"),
        ("t'''{x=\n}'''", "x"),
        ("t'''{x = \n}'''", "x "),
    ] {
        let ast::Expr::TemplateStr(string) = expression(text) else {
            panic!("a t-string: {text:?}");
        };
        let interpolation = string
            .values
            .iter()
            .find_map(|value| match value {
                ast::Expr::Interpolation(interpolation) => Some(interpolation),
                _ => None,
            })
            .expect("an interpolation");
        assert_eq!(
            interpolation.str,
            ast::ConstantValue::Text(Text::from(written)),
            "{text:?}"
        );
    }
}
