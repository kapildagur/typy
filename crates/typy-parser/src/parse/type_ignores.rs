//! The `type: ignore` comments a module lists when type comments are parsed (SYN-06).

use typy_lexer::{CommentKind, Token, TokenKind};

use crate::ast;

/// Returns the `type: ignore` comments of a source, with their lines and tags. The tag of a
/// comment that begins its line ends with a newline, as CPython's tokenizer reads the
/// line's newline with such a comment.
pub(super) fn type_ignores(text: &str, tokens: &[Token]) -> Vec<ast::TypeIgnore> {
    let mut line = 1_usize;
    let mut counted = 0_usize;
    let mut ignores = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.kind() != TokenKind::Comment(CommentKind::TypeIgnore) {
            continue;
        }
        let start = token.span().start() as usize;
        let before = &text.as_bytes()[counted..start];
        line += before
            .iter()
            .enumerate()
            .filter(|&(index, &byte)| {
                byte == b'\n' || (byte == b'\r' && before.get(index + 1) != Some(&b'\n'))
            })
            .count();
        counted = start;
        let (_, tag) = CommentKind::classify(&text[start..token.span().end() as usize]);
        let mut tag = tag.to_owned();
        if begins_its_line(&tokens[..index]) {
            tag.push('\n');
        }
        ignores.push(ast::TypeIgnore {
            lineno: i32::try_from(line).unwrap_or(i32::MAX),
            tag,
        });
    }
    ignores
}

/// Returns whether a comment after the tokens `before` begins its line: no token is between
/// it and the last newline. Spaces may be, and backslashes, which CPython reads as part of
/// a line's indentation.
fn begins_its_line(before: &[Token]) -> bool {
    before.last().is_none_or(|token| {
        matches!(
            token.kind(),
            TokenKind::Newline | TokenKind::NonLogicalNewline
        )
    })
}
