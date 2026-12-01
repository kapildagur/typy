use typy_lexer::{Source, Token, TokenKind, tokenize};

use super::grammar_tokens;

fn kinds(text: &str, type_comments: bool) -> Vec<TokenKind> {
    let source = Source::new(text).expect("a source");
    grammar_tokens(text, tokenize(&source).tokens(), type_comments)
        .iter()
        .map(Token::kind)
        .collect()
}

#[test]
fn comments_and_non_logical_newlines_are_no_tokens_of_the_grammar() {
    assert_eq!(
        kinds("x  # plain\n\n(1,\n 2)\n", false),
        kinds("x\n(1, 2)\n", false)
    );
}

#[test]
fn a_type_comment_is_its_text_after_type_and_the_spaces_that_follow() {
    for (text, comment) in [
        ("x = 1  # type: int\n", "int"),
        ("x = 1  #type:\tlist[int]  \n", "list[int]  "),
        ("x = 1  # type:\n", ""),
    ] {
        let source = Source::new(text).expect("a source");
        let tokens = grammar_tokens(text, tokenize(&source).tokens(), true);
        let token = tokens
            .iter()
            .find(|token| matches!(token.kind(), TokenKind::Comment(_)))
            .expect("a type comment");
        let span = token.span();
        assert_eq!(
            &text[span.start() as usize..span.end() as usize],
            comment,
            "{text:?}"
        );
    }
}

#[test]
fn type_comments_are_kept_only_when_asked_for() {
    let text = "x = 1  # type: int\n# plain\ny = 2  # type: ignore[name]\n";
    let without = kinds(text, false);
    let with = kinds(text, true);
    assert_eq!(with.len(), without.len() + 1);
    assert!(
        !with
            .iter()
            .any(|kind| matches!(kind, TokenKind::NonLogicalNewline))
    );
}

#[test]
fn a_line_of_only_a_type_comment_ends_with_a_newline_outside_brackets() {
    let kinds = kinds(
        "def f(a,  # type: int\n      ):\n    # type: (...) -> None\n    pass\n",
        true,
    );
    let comments: Vec<usize> = kinds
        .iter()
        .enumerate()
        .filter(|(_, kind)| matches!(kind, TokenKind::Comment(_)))
        .map(|(index, _)| index)
        .collect();
    assert_eq!(comments.len(), 2);
    assert_ne!(
        kinds[comments[0] + 1],
        TokenKind::Newline,
        "inside brackets"
    );
    assert_eq!(
        kinds[comments[1] + 1],
        TokenKind::Newline,
        "on a line of its own"
    );
}

/// Returns the text of each `NEWLINE` the grammar reads.
fn newlines(text: &str, type_comments: bool) -> Vec<&str> {
    let source = Source::new(text).expect("a source");
    grammar_tokens(text, tokenize(&source).tokens(), type_comments)
        .iter()
        .filter(|token| token.kind() == TokenKind::Newline)
        .map(|token| &text[token.span().start() as usize..token.span().end() as usize])
        .collect()
}

#[test]
fn a_newline_after_a_comment_starts_at_the_comment() {
    assert_eq!(newlines("try  # c\nx\n", false), ["# c\n", "\n"]);
    assert_eq!(newlines("try  # c", false), ["# c"]);
    assert_eq!(
        newlines("x = 1  # type: int\r\n", false),
        ["# type: int\r\n"]
    );
    assert_eq!(
        newlines("x = 1  # type: ignore\n", false),
        ["# type: ignore\n"]
    );
    assert_eq!(newlines("x = (1,  # c\n2)\n", false), ["\n"]);
}

#[test]
fn a_newline_after_a_type_comment_or_a_type_ignore_starts_at_the_newline() {
    assert_eq!(newlines("x = 1  # type: int\n", true), ["\n"]);
    assert_eq!(newlines("x = 1  # type: ignore[a]\n", true), ["\n"]);
    assert_eq!(newlines("x = 1  # plain\n", true), ["# plain\n"]);
}

/// Returns the offset and kind of each empty middle token the grammar reads.
fn empty_middles(text: &str) -> Vec<(u32, TokenKind)> {
    let source = Source::new(text).expect("a source");
    grammar_tokens(text, tokenize(&source).tokens(), false)
        .iter()
        .filter(|token| {
            token.span().is_empty()
                && matches!(
                    token.kind(),
                    TokenKind::FStringMiddle | TokenKind::TStringMiddle
                )
        })
        .map(|token| (token.span().start(), token.kind()))
        .collect()
}

#[test]
fn a_format_spec_that_reaches_its_brace_with_no_text_gets_an_empty_middle() {
    let f = TokenKind::FStringMiddle;
    for (text, expected) in [
        ("f'{x:}'\n", vec![(5, f)]),
        ("f'{x!r:}'\n", vec![(7, f)]),
        ("f'{x=:}'\n", vec![(6, f)]),
        ("f'{x:{y}}'\n", vec![(8, f)]),
        ("f'{x:{y}{z}}'\n", vec![(11, f)]),
        ("f'{ {1: 2}[1]:}'\n", vec![(14, f)]),
        ("f'{x[1:2]:}'\n", vec![(10, f)]),
        ("f'{(lambda: 1)():}'\n", vec![(17, f)]),
        ("t'{x:}'\n", vec![(5, TokenKind::TStringMiddle)]),
        ("f'{f\"{y:}\"}'\n", vec![(8, f)]),
    ] {
        assert_eq!(empty_middles(text), expected, "{text:?}");
    }
}

#[test]
fn a_format_spec_with_text_before_its_brace_gets_no_empty_middle() {
    for text in [
        "f'{x}'\n",
        "f'{x:a}'\n",
        "f'{x:{y}a}'\n",
        "f'{x!r}'\n",
        "f'{ {1: 2} }'\n",
        "'{x:}'\n",
    ] {
        assert_eq!(empty_middles(text), [], "{text:?}");
    }
}

#[test]
fn broken_strings_and_stray_braces_are_read_without_a_panic() {
    for text in [
        "f'{x:",
        "f'{x:\n",
        "}:}\n",
        "f'{x:{y'\n",
        "f'{x:{'\n",
        "f'{x)}'\n",
    ] {
        empty_middles(text);
    }
}
