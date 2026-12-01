use typy_lexer::{Source, Span, tokenize};

use super::{Piece, pieces};
use crate::ast;
use crate::engine::Parser;
use crate::tokens::grammar_tokens;
use crate::{ParseOptions, parse_module};

/// Returns the value of `text`, a module of one expression statement.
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

/// Returns the values of an f-string.
fn values(text: &str) -> Vec<ast::Expr> {
    match expression(text) {
        ast::Expr::JoinedStr(string) => string.values.clone(),
        other => panic!("an f-string in {text:?}, not {other:?}"),
    }
}

/// Returns the pieces of `text` as the texts of their tokens.
fn tokens_of(text: &str, raw: bool) -> Vec<&str> {
    pieces(text, raw)
        .into_iter()
        .map(|piece| &text[piece.token])
        .collect()
}

#[test]
fn a_piece_ends_after_the_first_brace_of_a_pair_and_its_token_holds_the_second() {
    assert_eq!(
        pieces("a{{b}}c", false),
        [
            Piece {
                text: 0..2,
                token: 0..3,
            },
            Piece {
                text: 3..5,
                token: 3..6,
            },
            Piece {
                text: 6..7,
                token: 6..7,
            },
        ]
    );
}

#[test]
fn a_piece_ends_where_cpython_s_tokenizer_ends_a_token() {
    for (text, raw, tokens) in [
        ("", false, vec![""]),
        ("abc", false, vec!["abc"]),
        ("{{", false, vec!["{{"]),
        ("{{{{", false, vec!["{{", "{{"]),
        ("\\N{BULLET}", false, vec!["\\N{BULLET}"]),
        ("\\N{BULLET}a", false, vec!["\\N{BULLET}", "a"]),
        (
            "a\\N{BULLET}\\N{BULLET}",
            false,
            vec!["a\\N{BULLET}", "\\N{BULLET}"],
        ),
        (
            "\\N{RIGHT CURLY BRACKET}}}",
            false,
            vec!["\\N{RIGHT CURLY BRACKET}", "}}"],
        ),
        ("\\{{\\}}", false, vec!["\\{{", "\\}}"]),
        ("\\\\N{{x}}", false, vec!["\\\\N{{", "x}}"]),
        ("\\N{{x}}", true, vec!["\\N{{", "x}}"]),
        ("\\N{x}", true, vec!["\\N{x}"]),
        ("{{\\\n", false, vec!["{{", "\\\n"]),
        ("\u{e9}\\\u{e9}{{", false, vec!["\u{e9}\\\u{e9}{{"]),
        ("a\\", false, vec!["a\\"]),
    ] {
        assert_eq!(tokens_of(text, raw), tokens, "{text:?}, raw {raw}");
    }
}

#[test]
fn text_a_line_continuation_leaves_empty_ends_at_the_piece_before_it() {
    for (text, span) in [
        ("f'a{{\\\n'", Span::new(2, 5)),
        ("f'\\N{BULLET}\\\n'", Span::new(2, 12)),
        ("f'{{\\\n\\\n'", Span::new(2, 4)),
        ("f'a\\\n'", Span::new(2, 5)),
    ] {
        let values = values(text);
        assert_eq!(values.len(), 1, "{text:?}");
        assert_eq!(values[0].span(), span, "{text:?}");
    }
}

#[test]
fn text_of_several_pieces_is_one_constant() {
    let values = values("f'a{{b\\N{BULLET}c'");
    let [ast::Expr::Constant(text)] = values.as_slice() else {
        panic!("one constant, not {values:?}");
    };
    assert_eq!(text.span, Span::new(2, 17));
    assert_eq!(text.value, ast::ConstantValue::Text("a{b\u{2022}c".into()));
}

#[test]
fn a_format_spec_of_several_pieces_is_a_constant_and_of_one_a_joined_str() {
    for (text, joined) in [
        ("f'{x:\\N{BULLET}a}'", false),
        ("f'{x:a\\N{BULLET}}'", true),
        ("f'{x:\\N{BULLET}\\\n}'", true),
    ] {
        let values = values(text);
        let [ast::Expr::FormattedValue(field)] = values.as_slice() else {
            panic!("one field in {text:?}, not {values:?}");
        };
        let spec = field.format_spec.as_deref().expect("a format spec");
        assert_eq!(
            matches!(spec, ast::Expr::JoinedStr(_)),
            joined,
            "{text:?}: {spec:?}"
        );
    }
}

#[test]
fn adjacent_literals_take_the_kind_of_the_first() {
    for (text, kind) in [("u'a' 'b'", Some("u")), ("'a' u'b'", None)] {
        let ast::Expr::Constant(constant) = expression(text) else {
            panic!("a constant in {text:?}");
        };
        assert_eq!(constant.kind.as_deref(), kind, "{text:?}");
    }
}

#[test]
fn the_string_the_tokenizer_is_in_is_none_past_the_end_of_a_line() {
    let text = "f'{x}'\ny\n";
    let source = Source::new(text).expect("a source");
    let parser: Parser<'_, ()> = Parser::new(
        text,
        grammar_tokens(text, tokenize(&source).tokens(), false),
    );
    let inside = parser
        .string_open_after(1)
        .expect("the f-string is open after its `{`");
    assert_eq!(inside.span(), Span::new(0, 2));
    let after = parser.tokens().len() - 1;
    assert_eq!(parser.string_open_after(after), None);
}
