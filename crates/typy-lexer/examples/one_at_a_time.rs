//! Reads tokens one at a time, up to the end of the first line.

use typy_lexer::{Lexer, Source, SourceError, TokenKind};

fn main() -> Result<(), SourceError> {
    let source = Source::new("x = 1\ny = 2\n")?;
    let mut lexer = Lexer::new(&source);
    for token in lexer.by_ref() {
        println!("{:?} {:?}", token.kind(), source.slice(token.span()));
        if token.kind() == TokenKind::Newline {
            break;
        }
    }
    println!("diagnostics so far: {}", lexer.diagnostics().len());
    Ok(())
}
