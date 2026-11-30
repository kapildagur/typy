//! Shows soft keywords and type comments, the tokens of typed Python.

use typy_lexer::{
    CommentKind, SoftKeyword, Source, SourceError, TokenKind, tokenize,
};

fn main() -> Result<(), SourceError> {
    let text = "\
type Pair[T] = tuple[T, T]
values = []  # type: list[int]
data = load()  # type: ignore[no-untyped-call]
";
    let source = Source::new(text)?;
    for token in tokenize(&source).tokens() {
        let piece = source.slice(token.span());
        match token.kind() {
            TokenKind::Name => {
                if let Some(keyword) = SoftKeyword::from_name(piece) {
                    println!("{piece:?} is the soft keyword {keyword:?}");
                }
            }
            TokenKind::Comment(_) => {
                let (kind, held) = CommentKind::classify(piece);
                println!("{piece:?} is {kind:?}, holding {held:?}");
            }
            _ => {}
        }
    }
    Ok(())
}
