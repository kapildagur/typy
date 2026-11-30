//! Prints each lexical error and warning of a source as CPython reports it.

use typy_lexer::{LineIndex, Source, SourceError, tokenize};

fn main() -> Result<(), SourceError> {
    let text = "mask = 0b12\nname = 'unclosed\nprice = 1if ready else 2\n";
    let source = Source::new(text)?;
    let lines = LineIndex::new(text);
    let tokens = tokenize(&source);
    for diagnostic in tokens.diagnostics() {
        let line = lines.position(text, diagnostic.span().start()).line;
        let class = diagnostic.kind().class().name();
        println!("line {line}: {class}: {}", diagnostic.message());
    }
    println!("refused: {}", tokens.has_errors());
    Ok(())
}
