use super::interpolated_pieces;

/// Returns each piece of `text`, at offset 100, as its text and its token.
fn pieces(text: &str, raw: bool) -> Vec<(&str, &str)> {
    interpolated_pieces(text, 100, raw)
        .into_iter()
        .map(|piece| {
            let slice = |span: crate::source::Span| {
                &text[span.start() as usize - 100..span.end() as usize - 100]
            };
            (slice(piece.text()), slice(piece.token()))
        })
        .collect()
}

#[test]
fn a_piece_ends_after_the_first_brace_of_a_doubled_brace() {
    assert_eq!(pieces("ab", false), [("ab", "ab")]);
    assert_eq!(pieces("a{{b", false), [("a{", "a{{"), ("b", "b")]);
    assert_eq!(pieces("a}}", false), [("a}", "a}}")]);
    assert_eq!(pieces("{{}}", true), [("{", "{{"), ("}", "}}")]);
}

#[test]
fn empty_text_is_one_empty_piece() {
    assert_eq!(pieces("", false), [("", "")]);
}

#[test]
fn a_piece_ends_after_a_named_escape_unless_the_string_is_raw() {
    assert_eq!(
        pieces("ab\\N{BULLET}cd", false),
        [("ab\\N{BULLET}", "ab\\N{BULLET}"), ("cd", "cd")]
    );
    assert_eq!(
        pieces("\\N{BULLET}{{x", false),
        [("\\N{BULLET}", "\\N{BULLET}"), ("{", "{{"), ("x", "x")]
    );
    assert_eq!(pieces("\\N{AB", false), [("\\N{AB", "\\N{AB")]);
}

#[test]
fn a_backslash_keeps_the_character_after_it_but_a_brace_from_ending_a_piece() {
    assert_eq!(pieces("\\{{x", false), [("\\{", "\\{{"), ("x", "x")]);
    assert_eq!(pieces("\\\\{{", false), [("\\\\{", "\\\\{{")]);
    assert_eq!(pieces("\\}}", true), [("\\}", "\\}}")]);
    assert_eq!(pieces("a\\", false), [("a\\", "a\\")]);
    // `\N` without a `{` after it is no named escape: its piece goes on.
    assert_eq!(pieces("\\Nab}}", false), [("\\Nab}", "\\Nab}}")]);
}

#[test]
fn a_piece_ends_where_cpython_s_tokenizer_ends_a_token() {
    for (text, raw, tokens) in [
        ("", false, vec![""]),
        ("abc", false, vec!["abc"]),
        ("{{", false, vec!["{{"]),
        ("{{{{", false, vec!["{{", "{{"]),
        ("\\N{BULLET}", false, vec!["\\N{BULLET}"]),
        ("\\N{BULLET}a", false, vec!["\\N{BULLET}", "a"]),
        (
            "a\\N{BULLET}\\N{BULLET}",
            false,
            vec!["a\\N{BULLET}", "\\N{BULLET}"],
        ),
        (
            "\\N{RIGHT CURLY BRACKET}}}",
            false,
            vec!["\\N{RIGHT CURLY BRACKET}", "}}"],
        ),
        ("\\{{\\}}", false, vec!["\\{{", "\\}}"]),
        ("\\\\N{{x}}", false, vec!["\\\\N{{", "x}}"]),
        ("\\N{{x}}", true, vec!["\\N{{", "x}}"]),
        ("\\N{x}", true, vec!["\\N{x}"]),
        ("{{\\\n", false, vec!["{{", "\\\n"]),
        ("\u{e9}\\\u{e9}{{", false, vec!["\u{e9}\\\u{e9}{{"]),
        ("a\\", false, vec!["a\\"]),
    ] {
        let tokens_of: Vec<&str> = pieces(text, raw)
            .into_iter()
            .map(|(_, token)| token)
            .collect();
        assert_eq!(tokens_of, tokens, "{text:?}, raw {raw}");
    }
}
