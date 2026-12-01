//! Prints the value of each numeric literal of a source.

use typy_lexer::{
    Number, Source, SourceError, TokenKind, decode_number, tokenize,
};

fn main() -> Result<(), SourceError> {
    let text = "size = 0x_ff\nbig = 2_000_000_000_000_000_000_000\n\
                rate = 1.5e-3\nwave = 2j\n";
    let source = Source::new(text)?;
    for token in tokenize(&source).tokens() {
        if !matches!(token.kind(), TokenKind::Number(_)) {
            continue;
        }
        let literal = source.slice(token.span());
        let decoded = decode_number(literal, token.span().start());
        match decoded.value() {
            Number::Integer(value) => {
                let limbs = value.limbs().len();
                println!("{literal}: int {value} in {limbs} limb(s)");
            }
            Number::Float(value) => println!("{literal}: float {value}"),
            Number::Imaginary(value) => {
                println!("{literal}: imaginary {value}");
            }
        }
    }
    Ok(())
}
