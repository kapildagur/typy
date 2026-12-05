//! Tests of the crate root: the public API is exactly the names the design documents. The
//! helpers the tests of the checker share are here.

use std::ops::Range;

use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};

use typy_resolve::resolve_module;

use crate::builtins::Builtins;
use crate::program::check_module;

/// The names the crate root exports, which section 3 of the checker's design documents
/// as they are built.
const PUBLIC_NAMES: [&str; 3] = [
    "builtins::Builtins",
    "program::check_module",
    "typed::{Callee, Constant, Expr, ExprKind, Fill, MethodRef, Stmt, TypedModule, Variable}",
];

/// The classes every stub of the tests starts with.
const ROOT: &str = "class object: ...\nclass NoneType: ...\n";

/// Returns the built-ins of a stub of `ROOT` and `text`.
pub(crate) fn stub(text: &str) -> Builtins {
    Builtins::from_stub(&format!("{ROOT}{text}")).expect("a stub the reader reads")
}

/// A diagnostic as the tests compare it: its code, its message and its bytes.
pub(crate) type Refusal = (String, String, Range<u32>);

/// Returns the text of the typed tree of `text`, checked against `builtins`, or each of
/// its diagnostics.
pub(crate) fn check(text: &str, builtins: &Builtins) -> Result<String, Vec<Refusal>> {
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    // A snippet may test a rule of the checker on what the resolver refuses before the
    // checker sees it, such as `return` at module level; it is checked against the names
    // of a module that binds none.
    let table = resolve_module(parsed.module(), &source).unwrap_or_else(|_| {
        let empty = Source::new("").expect("a source");
        let module = parse_module(&empty, ParseOptions::default()).expect("valid Python");
        resolve_module(module.module(), &empty).expect("an empty module resolves")
    });
    check_module(parsed.module(), &table, builtins)
        .map(|module| module.dump())
        .map_err(|diagnostics| {
            diagnostics
                .iter()
                .map(|diagnostic| {
                    (
                        diagnostic.code().to_string(),
                        diagnostic.message().to_owned(),
                        diagnostic.span(),
                    )
                })
                .collect()
        })
}

/// Returns the one diagnostic `text` gets against `builtins`: its code and its message.
pub(crate) fn refusal(text: &str, builtins: &Builtins) -> (String, String) {
    let refusals = check(text, builtins).expect_err("a refusal");
    assert_eq!(refusals.len(), 1, "{text:?}: {refusals:?}");
    let (code, message, _) = refusals.into_iter().next().expect("one refusal");
    (code, message)
}

/// Returns the names `lib.rs` makes public.
fn exported_names() -> Vec<String> {
    let mut names: Vec<String> = include_str!("lib.rs")
        .lines()
        .filter_map(|line| line.strip_prefix("pub use "))
        .map(|name| name.trim_end_matches(';').to_owned())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn the_public_api_is_the_documented_list_of_names() {
    let mut documented: Vec<String> = PUBLIC_NAMES.iter().map(|&name| name.to_owned()).collect();
    documented.sort_unstable();
    assert_eq!(exported_names(), documented);
}
