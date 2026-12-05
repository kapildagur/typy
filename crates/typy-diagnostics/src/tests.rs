//! Tests of the crate root: the public API is exactly the names the design documents.

/// The names the crate root exports, which section 3 of the diagnostics' design
/// documents.
const PUBLIC_NAMES: [&str; 3] = [
    "code::{Code, Family}",
    "diagnostic::{Diagnostic, Help, Label, Severity}",
    "render::render",
];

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
