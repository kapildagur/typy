//! The tokens the grammar reads: the lexer's, without comments and non-logical newlines.

#[cfg(test)]
mod tests;

use typy_lexer::{CommentKind, Span, Token, TokenKind};

/// Returns the tokens of `tokens` the grammar reads, in order: every token but comments and
/// non-logical newlines. When `type_comments` asks for them (SYN-06), a type comment is
/// kept as its text after `type:`, and the end of a line that holds only a type comment,
/// outside brackets, is a `NEWLINE`, as CPython's tokenizer gives them. A `type: ignore` comment is no token of the
/// grammar; the module lists it.
pub(crate) fn grammar_tokens(text: &str, tokens: &[Token], type_comments: bool) -> Vec<Token> {
    let mut kept = Vec::with_capacity(tokens.len());
    let mut depth = 0_u32;
    let mut after_type_comment = false;
    for &token in tokens {
        let follows_type_comment = std::mem::take(&mut after_type_comment);
        match token.kind() {
            TokenKind::Comment(CommentKind::Type) if type_comments => {
                // CPython's TYPE_COMMENT token is the text after `type:`.
                let comment = &text[token.span().start() as usize..token.span().end() as usize];
                let (_, annotation) = CommentKind::classify(comment);
                let start = token.span().end() - u32::try_from(annotation.len()).unwrap_or(0);
                kept.push(Token::new(
                    token.kind(),
                    Span::new(start, token.span().end()),
                ));
                after_type_comment = true;
            }
            TokenKind::NonLogicalNewline if follows_type_comment && depth == 0 => {
                kept.push(Token::new(TokenKind::Newline, token.span()));
            }
            TokenKind::NonLogicalNewline | TokenKind::Comment(_) => {}
            TokenKind::Operator(_) => {
                match &text[token.span().start() as usize..token.span().end() as usize] {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" => depth = depth.saturating_sub(1),
                    _ => {}
                }
                kept.push(token);
            }
            _ => kept.push(token),
        }
    }
    kept
}
