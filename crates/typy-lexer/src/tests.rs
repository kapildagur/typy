//! Tests of the crate root: the public API is exactly the names the reference documents.

/// The names the crate root exports, which section 3 of the detailed design documents.
const PUBLIC_NAMES: [&str; 37] = [
    "CommentKind",
    "Decoded",
    "Diagnostic",
    "DiagnosticClass",
    "DiagnosticKind",
    "EscapeProblem",
    "Integer",
    "InterpolatedKind",
    "InterpolatedPiece",
    "Keyword",
    "Lexer",
    "LineIndex",
    "LiteralForm",
    "MAX_SOURCE_LENGTH",
    "Number",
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
    "StringValue",
    "Text",
    "Token",
    "TokenKind",
    "Tokens",
    "decode_interpolated_text",
    "decode_number",
    "decode_string",
    "interpolated_pieces",
    "normalize_name",
    "tokenize",
];

/// Returns the names the `pub use` items of `lib.rs` export, each item on one line or
/// several, as `rustfmt` wraps it.
fn exported_names() -> Vec<String> {
    let library = include_str!("lib.rs");
    let mut names: Vec<String> = library
        .split(';')
        .filter_map(|item| item.trim_start().strip_prefix("pub use "))
        .flat_map(|path| {
            let items: String = path.split_whitespace().collect();
            let items = items.as_str();
            let items = items.rsplit_once("::{").map_or_else(
                || items.rsplit_once("::").map_or(items, |(_, item)| item),
                |(_, list)| list.trim_end_matches('}'),
            );
            items
                .split(',')
                .filter(|item| !item.is_empty())
                .map(str::to_owned)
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
