//! Tests of the crate root: the public API is exactly the names the design documents.

/// The names the crate root exports, which section 3 of the parser's design documents.
const PUBLIC_NAMES: [&str; 4] = [
    "ast",
    "dump::dump",
    "errors::{ErrorClass, SyntaxError}",
    "parse::{ParseOptions, Parsed, parse_module}",
];

/// Returns the modules and names `lib.rs` makes public.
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
