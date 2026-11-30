//! Prints the tokens of an annotated generic function.

use typy_lexer::{Source, SourceError, tokenize};

fn main() -> Result<(), SourceError> {
    let text = "def first[T = int](items: list[T]) -> T | None: ...";
    let source = Source::new(text)?;
    for token in tokenize(&source).tokens() {
        let kind = format!("{:?}", token.kind());
        println!("{kind:<30} {:?}", source.slice(token.span()));
    }
    Ok(())
}
