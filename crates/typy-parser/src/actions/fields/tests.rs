use super::{identifier_repr, strip_comments, strip_debug_text};

#[test]
fn an_identifier_is_quoted_with_the_characters_python_does_not_print_escaped() {
    for (identifier, quoted) in [
        ("rr", "'rr'"),
        ("r\u{e9}", "'r\u{e9}'"),
        ("r\u{200c}", "'r\\u200c'"),
        ("r\u{200d}x", "'r\\u200dx'"),
    ] {
        assert_eq!(identifier_repr(identifier), quoted, "{identifier:?}");
    }
}

#[test]
fn a_debug_text_loses_its_equals_sign_and_what_follows_it() {
    for (text, stripped) in [
        ("x=", "x"),
        ("x = ", "x "),
        ("x =\n", "x "),
        ("x =\\\n", "x "),
        ("x =\\\n\\\n ", "x "),
        ("x = \\", "x = \\"),
        ("x", "x"),
        ("", ""),
        ("=", ""),
    ] {
        assert_eq!(strip_debug_text(text), stripped, "{text:?}");
    }
}

#[test]
fn a_comment_is_dropped_to_its_line_s_end_outside_strings() {
    for (text, stripped) in [
        ("x", "x"),
        ("x # note\n=", "x \n="),
        ("x # note", "x "),
        ("'#' # note\n", "'#' \n"),
        ("\"it's\" # note\n", "\"it's\" \n"),
        ("'\\'#' + x", "'\\'#' + x"),
        ("\\#x", "\\#x"),
        ("\u{e9} # \u{e9}\n\u{e9}", "\u{e9} \n\u{e9}"),
        ("x\\", "x\\"),
    ] {
        assert_eq!(strip_comments(text), stripped, "{text:?}");
    }
}
