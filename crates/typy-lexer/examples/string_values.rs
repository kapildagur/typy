//! Prints the value of each string literal of a source, and its warnings.

use typy_lexer::{
    Source, SourceError, StringValue, TokenKind, decode_string, tokenize,
};

fn main() -> Result<(), SourceError> {
    let text = "name = 'caf\\N{LATIN SMALL LETTER E WITH ACUTE}'\n\
                raw = r'C:\\new'\nmagic = b'\\x89PNG'\n\
                path = 'C:\\dir'\npair = '\\ud83d\\ude00'\n";
    let source = Source::new(text)?;
    for token in tokenize(&source).tokens() {
        if !matches!(token.kind(), TokenKind::String(..)) {
            continue;
        }
        let literal = source.slice(token.span());
        let decoded = decode_string(literal, token.span().start());
        match decoded.value() {
            StringValue::Text(value) => {
                let length = value.len();
                println!("{literal}: str {value:?} of {length}");
            }
            StringValue::Bytes(value) => {
                println!("{literal}: bytes {value:?}");
            }
        }
        for diagnostic in decoded.diagnostics() {
            let class = diagnostic.kind().class().name();
            println!("    {class}: {:?}", diagnostic.kind());
        }
    }
    Ok(())
}
