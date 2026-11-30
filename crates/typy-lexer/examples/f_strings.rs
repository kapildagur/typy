//! Prints the tokens of an f-string with a nested field.

use typy_lexer::{Source, SourceError, tokenize};

fn main() -> Result<(), SourceError> {
    let source = Source::new("f\"total: {price:>{width}}!\"")?;
    for token in tokenize(&source).tokens() {
        let kind = format!("{:?}", token.kind());
        println!("{kind:<45} {:?}", source.slice(token.span()));
    }
    Ok(())
}
