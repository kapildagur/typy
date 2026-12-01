//! The tokens the grammar reads: the lexer's, without comments and non-logical newlines.

mod format_specs;
#[cfg(test)]
mod tests;

use typy_lexer::{CommentKind, Operator, Span, Token, TokenKind};

use format_specs::FormatSpecs;

/// Returns the tokens of `tokens` the grammar reads, in order: every token but comments and
/// non-logical newlines. A `NEWLINE` after a comment starts where the comment does, as
/// CPython's tokenizer skips the comment as part of the `NEWLINE`. When `type_comments` asks
/// for them (SYN-06), a type comment is kept as its text after `type:`, and the end of a
/// line that holds only a type comment, outside brackets, is a `NEWLINE`, as CPython's
/// tokenizer gives them. A `type: ignore` comment is then no token of the grammar, and the
/// module lists it. A format spec that reaches its `}` with no text gets the empty middle
/// token CPython's tokenizer gives there.
pub(crate) fn grammar_tokens(text: &str, tokens: &[Token], type_comments: bool) -> Vec<Token> {
    let mut kept = Vec::with_capacity(tokens.len());
    let mut depth = 0_u32;
    let mut after_type_comment = false;
    let mut skipped_comment = None;
    let mut format_specs = FormatSpecs::default();
    for &token in tokens {
        kept.extend(format_specs.before(token));
        let follows_type_comment = std::mem::take(&mut after_type_comment);
        let follows_comment: Option<Span> = skipped_comment.take();
        match token.kind() {
            TokenKind::Comment(CommentKind::Type) if type_comments => {
                kept.push(type_comment(text, token));
                after_type_comment = true;
            }
            // CPython's tokenizer gives a `type: ignore` a token of its own, which the
            // parser skips, so the `NEWLINE` after it starts at the newline.
            TokenKind::Comment(CommentKind::TypeIgnore) if type_comments => {}
            TokenKind::Comment(_) => skipped_comment = Some(token.span()),
            TokenKind::Newline => {
                let start = follows_comment.map_or(token.span().start(), Span::start);
                kept.push(Token::new(
                    TokenKind::Newline,
                    Span::new(start, token.span().end()),
                ));
            }
            TokenKind::NonLogicalNewline if follows_type_comment && depth == 0 => {
                kept.push(Token::new(TokenKind::Newline, token.span()));
            }
            TokenKind::NonLogicalNewline => {}
            TokenKind::Operator(operator) => {
                if operator.closing_bracket().is_some() {
                    depth += 1;
                } else if matches!(
                    operator,
                    Operator::RightParenthesis | Operator::RightBracket | Operator::RightBrace
                ) {
                    depth = depth.saturating_sub(1);
                }
                kept.push(token);
            }
            _ => kept.push(token),
        }
    }
    kept
}

/// Returns CPython's `TYPE_COMMENT` token for the type comment `comment`: its text after
/// `type:` and the spaces that follow.
fn type_comment(text: &str, comment: Token) -> Token {
    let span = comment.span();
    let (_, annotation) = CommentKind::classify(&text[span.start() as usize..span.end() as usize]);
    let start = span.end() - u32::try_from(annotation.len()).unwrap_or(0);
    Token::new(comment.kind(), Span::new(start, span.end()))
}
