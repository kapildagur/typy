use typy_lexer::{Source, Span, Text, tokenize};

use super::{TargetsType, expression_name, set_expr_context};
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
