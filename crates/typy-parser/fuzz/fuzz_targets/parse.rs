//! Parses the text libFuzzer makes, with type comments and without, and checks what the
//! parser promises for any input: no panic, and a tree or an error placed inside the
//! source on character boundaries (SYN-02, NFR-36).

#![no_main]

use libfuzzer_sys::fuzz_target;
use typy_lexer::{Source, Span};
use typy_parser::{ParseOptions, ast, parse_module};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(source) = Source::new(text) else {
        return;
    };
    let inside = |span: Span| {
        assert!(span.start() <= span.end(), "{span:?} ends before it starts");
        assert!(span.end() as usize <= text.len(), "{span:?} past the end");
        assert!(
            text.is_char_boundary(span.start() as usize),
            "{span:?} inside a character"
        );
        assert!(
            text.is_char_boundary(span.end() as usize),
            "{span:?} inside a character"
        );
    };
    for type_comments in [false, true] {
        let options = ParseOptions::default().with_type_comments(type_comments);
        match parse_module(&source, options) {
            Ok(parsed) => {
                for statement in &parsed.module().body {
                    inside(statement.span());
                    if let ast::Stmt::Expr(expression) = statement {
                        inside(expression.value.span());
                    }
                }
            }
            Err(error) => {
                inside(error.place().expect("the parser places each error"));
                assert!(!error.message().is_empty(), "an error without a message");
            }
        }
    }
});
