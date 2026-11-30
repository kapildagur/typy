//! Prints the tokens of a short typed function with their positions.

use typy_lexer::{LineIndex, Source, SourceError, tokenize};

fn main() -> Result<(), SourceError> {
    let text = "def area(side: float) -> float:\n    return side ** 2\n";
    let source = Source::new(text)?;
    let lines = LineIndex::new(text);
    for token in tokenize(&source).tokens() {
        let position = lines.position(text, token.span().start());
        let at = format!("{}:{}", position.line, position.column);
        let kind = format!("{:?}", token.kind());
        let piece = source.slice(token.span());
        println!("{at:<5} {kind:<28} {piece:?}");
    }
    Ok(())
}
