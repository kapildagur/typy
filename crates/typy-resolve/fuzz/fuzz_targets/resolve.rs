//! Resolves the module the parser builds from the text libFuzzer makes, and checks what the
//! resolver promises for any module: no panic, the same tables or error each time, and
//! tables and errors placed inside the source on character boundaries (NFR-39).

#![no_main]

use libfuzzer_sys::fuzz_target;
use typy_lexer::Source;
use typy_parser::{ErrorClass, ParseOptions, parse_module};
use typy_resolve::{TableKind, resolve_module};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let Ok(source) = Source::new(text) else {
        return;
    };
    let Ok(parsed) = parse_module(&source, ParseOptions::default()) else {
        return;
    };
    let inside = |offset: u32| {
        let offset = offset as usize;
        assert!(
            offset <= text.len() && text.is_char_boundary(offset),
            "{offset} is outside the source or inside a character"
        );
    };
    let resolved = resolve_module(parsed.module(), &source);
    // Each hash map of a run orders its names in its own way, so a second run shows any
    // result that hangs on that order.
    assert_eq!(
        resolved,
        resolve_module(parsed.module(), &source),
        "a second run differs"
    );
    match resolved {
        Ok(tables) => {
            let module = tables.module();
            assert_eq!(
                (module.kind(), module.name(), module.start()),
                (TableKind::Module, "top", None)
            );
            for (index, table) in tables.tables().enumerate() {
                if index > 0 {
                    let start = table.start().expect("each table but the module's has one");
                    inside(start);
                }
                assert!(
                    table
                        .symbols()
                        .windows(2)
                        .all(|pair| pair[0].name() < pair[1].name()),
                    "the symbols of {} are not sorted once each",
                    table.name()
                );
            }
        }
        Err(error) => {
            assert!(!error.message().is_empty(), "an error without a message");
            match error.place() {
                Some(span) => {
                    assert!(span.start() <= span.end(), "{span:?} ends before it starts");
                    inside(span.start());
                    inside(span.end());
                }
                None => assert!(
                    matches!(
                        error.class(),
                        ErrorClass::SyntaxError
                            | ErrorClass::ValueError
                            | ErrorClass::UnicodeEncodeError
                    ),
                    "{error:?} has no place"
                ),
            }
        }
    }
});
