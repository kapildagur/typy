//! The `<>` operator, which CPython's tokenizer gives as one `NOTEQUAL` token once `from
//! __future__ import barry_as_FLUFL` is read, where the lexer gives `<` and `>`.

use typy_lexer::{Operator, Span, Token, TokenKind};

/// The longest operator, in bytes.
const LONGEST_OPERATOR: u32 = 3;

/// Returns the tokens CPython's tokenizer gives in place of `tokens`, which start with a `<`
/// it has not read yet, and how many of `tokens` they replace; `None` when no operator that
/// starts with `>` follows the `<` with nothing between.
///
/// The `<` and the `>` become one `<>`. Where the lexer read the `>` as part of a longer
/// operator, such as `>=`, CPython reads the operators after the `<>` again, each the longest
/// it can, until one ends where one of the lexer's ends. That never gives more tokens than
/// the lexer gave for the same characters, so each token has a position to go to.
pub(super) fn join(text: &str, tokens: &[Token]) -> Option<(Vec<Token>, usize)> {
    let [less, greater, ..] = tokens else {
        return None;
    };
    let TokenKind::Operator(after) = greater.kind() else {
        return None;
    };
    if less.kind() != TokenKind::Operator(Operator::Less)
        || greater.span().start() != less.span().end()
        || !after.text().starts_with('>')
    {
        return None;
    }
    let start = less.span().start();
    let mut joined = vec![Token::new(
        TokenKind::Operator(Operator::NotEqual),
        Span::new(start, start + 2),
    )];
    let operators = adjacent_operators(&tokens[1..]);
    let run_end = operators
        .last()
        .map_or(start + 2, |token| token.span().end());
    let mut offset = start + 2;
    loop {
        let replaced = 1 + operators
            .iter()
            .take_while(|token| token.span().end() <= offset)
            .count();
        if tokens[replaced - 1].span().end() == offset {
            return Some((joined, replaced));
        }
        let (operator, length) = longest_operator(text, offset, run_end)?;
        joined.push(Token::new(
            TokenKind::Operator(operator),
            Span::new(offset, offset + length),
        ));
        offset += length;
    }
}

/// Returns the operators at the start of `tokens`, each starting where the one before ends.
fn adjacent_operators(tokens: &[Token]) -> &[Token] {
    let count = tokens
        .iter()
        .enumerate()
        .take_while(|&(index, token)| {
            matches!(token.kind(), TokenKind::Operator(_))
                && (index == 0 || tokens[index - 1].span().end() == token.span().start())
        })
        .count();
    &tokens[..count]
}

/// Returns the longest operator that starts at `offset` and ends by `end`, and its length.
/// Each character of an operator is an operator too, so one is found at each character of
/// the lexer's operators.
fn longest_operator(text: &str, offset: u32, end: u32) -> Option<(Operator, u32)> {
    (1..=LONGEST_OPERATOR.min(end - offset))
        .rev()
        .find_map(|length| {
            text.get(offset as usize..(offset + length) as usize)
                .and_then(Operator::from_text)
                .map(|operator| (operator, length))
        })
}
