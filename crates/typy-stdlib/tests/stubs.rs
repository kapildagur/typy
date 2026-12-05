//! Every stub is Python 3.15 that CPython's parser accepts, so the checker reads it as it
//! reads a program.

use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};

#[test]
fn the_built_ins_stub_parses() {
    let source = Source::new(typy_stdlib::BUILTINS).expect("a source within the limits");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    assert!(parsed.module().body.len() > 1);
}
