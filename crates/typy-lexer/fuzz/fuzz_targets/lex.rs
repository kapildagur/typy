//! Lexes the text libFuzzer makes, and checks what the lexer promises for any input: no
//! panic, tokens in order inside the source and ending with `EndOfFile`, a value for every
//! literal and name, and diagnostics placed on character boundaries (NFR-02, NFR-06).

#![no_main]

use libfuzzer_sys::fuzz_target;
use typy_lexer::{
    Diagnostic, LineIndex, Source, Span, TokenKind, decode_interpolated_text, decode_number,
    decode_string, normalize_name, tokenize,
};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(source) = Source::new(text) else {
        return;
    };
    let lines = LineIndex::new(text);
    let place = |span: Span| {
        assert!(span.end() as usize <= text.len(), "{span:?} past the end");
        lines.position(text, span.start());
        lines.position(text, span.end());
    };
    let check = |diagnostics: &[Diagnostic]| {
        for diagnostic in diagnostics {
            place(diagnostic.span());
            assert!(!diagnostic.message().is_empty());
        }
    };
    let tokens = tokenize(&source);
    let mut previous_end = 0;
    for token in tokens.tokens() {
        let span = token.span();
        assert!(
            span.start() >= previous_end,
            "{token:?} overlaps the token before it"
        );
        previous_end = span.end();
        place(span);
        let literal = source.slice(span);
        let start = span.start();
        match token.kind() {
            TokenKind::Number(_) => check(decode_number(literal, start).diagnostics()),
            TokenKind::String(..) => check(decode_string(literal, start).diagnostics()),
            TokenKind::FStringMiddle | TokenKind::TStringMiddle => {
                check(decode_interpolated_text(literal, start, false).diagnostics());
                check(decode_interpolated_text(literal, start, true).diagnostics());
            }
            TokenKind::Name => {
                let _ = normalize_name(literal);
            }
            _ => {}
        }
    }
    let last = tokens.tokens().last().map(|token| token.kind());
    assert_eq!(last, Some(TokenKind::EndOfFile));
    check(tokens.diagnostics());
});
