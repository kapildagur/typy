//! Matches on a token's kind with a wildcard arm, as `TokenKind` is
//! non-exhaustive.

use typy_lexer::{Source, TokenKind, tokenize};

fn main() {
    let source = Source::new("total = price * 2\n")
        .expect("a source within the limits");
    for token in tokenize(&source).tokens() {
        let role = match token.kind() {
            TokenKind::Name => "name",
            TokenKind::Number(_) => "number",
            TokenKind::Operator(_) => "operator",
            // A later release may add a kind, so the match needs this arm.
            _ => "other",
        };
        println!("{role:9} {:?}", source.slice(token.span()));
    }
}
