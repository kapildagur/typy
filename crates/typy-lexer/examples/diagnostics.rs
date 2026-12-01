//! Prints each lexical error and warning of a source as CPython reports it.

use typy_lexer::{LineIndex, Source, SourceError, tokenize};

fn main() -> Result<(), SourceError> {
    let text = "mask = 0b12\nname = 'unclosed\nprice = 1if ready else 2\n";
    let source = Source::new(text)?;
    let lines = LineIndex::new(text);
    let tokens = tokenize(&source);
    for diagnostic in tokens.diagnostics() {
        let place = lines.position(text, diagnostic.span().start());
        // CPython counts columns from 1.
        let (line, column) = (place.line, place.column + 1);
        let class = diagnostic.kind().class().name();
        let message = diagnostic.message();
        println!("line {line}, column {column}: {class}: {message}");
    }
    println!("refused: {}", tokens.has_errors());
    Ok(())
}
