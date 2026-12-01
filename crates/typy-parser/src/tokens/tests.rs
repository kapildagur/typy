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
