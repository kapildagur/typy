//! Prints the kind and the text of each token of a short typed function.

use typy_lexer::{Source, SourceError, tokenize};

fn main() -> Result<(), SourceError> {
    let text = "def area(side: float) -> float:\n    return side ** 2\n";
    let source = Source::new(text)?;
    for token in tokenize(&source).tokens() {
        println!("{:?} {:?}", token.kind(), source.slice(token.span()));
    }
    Ok(())
}
