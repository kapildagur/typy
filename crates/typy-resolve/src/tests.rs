//! Tests of the crate root: the public API is exactly the names the design documents.
//! The helpers the tests of the passes share with the oracle tests are loaded here, once.

#[path = "../tests/support/dump.rs"]
pub(crate) mod dump;
#[path = "../tests/support/place.rs"]
pub(crate) mod place;

use crate::table::{SymbolTable, Table};

/// Runs `walk` on a thread with a stack of 1 GiB, which holds the deepest tree the first
/// pass walks in a debug build, for the tests that run it without `resolve_module`.
pub(crate) fn with_large_stack<T: Send + 'static>(walk: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(walk)
        .expect("a thread")
        .join()
        .expect("no panic")
}

/// The names the crate root exports, which section 3 of the resolver's design documents.
const PUBLIC_NAMES: [&str; 3] = [
    "mangle::mangle",
    "resolve::resolve_module",
    "table::{Flags, Scope, Symbol, SymbolTable, Table, TableKind}",
];

/// Returns the names `lib.rs` makes public.
fn exported_names() -> Vec<String> {
    let mut names: Vec<String> = include_str!("lib.rs")
        .split(';')
        .filter_map(|item| {
            let code: String = item
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join(" ");
            let code = code.trim_start().to_owned();
            code.strip_prefix("pub mod ")
                .or_else(|| code.strip_prefix("pub use "))
                .map(|name| name.trim().to_owned())
        })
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
