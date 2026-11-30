//! Tests of the crate root: the public API is exactly the names the reference documents.

/// The names the crate root exports, which section 3 of the detailed design documents.
const PUBLIC_NAMES: [&str; 25] = [
    "CommentKind",
    "Diagnostic",
    "DiagnosticClass",
    "DiagnosticKind",
    "InterpolatedKind",
    "Keyword",
    "Lexer",
    "LineIndex",
    "LiteralForm",
    "MAX_SOURCE_LENGTH",
    "NumberKind",
    "Operator",
    "OperatorGroup",
    "Position",
    "Quotes",
    "Severity",
    "SoftKeyword",
    "Source",
    "SourceError",
    "Span",
    "StringPrefix",
    "Token",
    "TokenKind",
    "Tokens",
    "tokenize",
];

/// Returns the names `pub use` lines of `lib.rs` export.
fn exported_names() -> Vec<String> {
    let library = include_str!("lib.rs");
    let mut names: Vec<String> = library
        .lines()
        .filter_map(|line| line.strip_prefix("pub use "))
        .flat_map(|path| {
            let items = path.trim_end_matches(';');
            let items = items.rsplit_once("::{").map_or_else(
                || items.rsplit_once("::").map_or(items, |(_, item)| item),
                |(_, list)| list.trim_end_matches('}'),
            );
            items
                .split(',')
                .map(|item| item.trim().to_owned())
                .collect::<Vec<_>>()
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
