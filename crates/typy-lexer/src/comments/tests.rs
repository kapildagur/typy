//! Tests of comments and their kinds.

use super::{CommentKind, scan};
use crate::source::{Cursor, Source};

#[test]
fn comments_are_classified_as_cpython_reads_type_comments() {
    let cases = [
        ("# a plain comment", CommentKind::Plain, "# a plain comment"),
        ("#", CommentKind::Plain, "#"),
        ("# type: int", CommentKind::Type, "int"),
        ("#type:int", CommentKind::Type, "int"),
        ("# \t type:\t list[int]", CommentKind::Type, "list[int]"),
        (
            "# type: (int, str) -> None",
            CommentKind::Type,
            "(int, str) -> None",
        ),
        ("# type: ignore", CommentKind::TypeIgnore, ""),
        ("# type: ignore[misc]", CommentKind::TypeIgnore, "[misc]"),
        (
            "# type: ignore  # another comment",
            CommentKind::TypeIgnore,
            "  # another comment",
        ),
        ("# type: ignore_this", CommentKind::TypeIgnore, "_this"),
        ("# type: ignored", CommentKind::Type, "ignored"),
        ("# type: ignore9", CommentKind::Type, "ignore9"),
        ("# type: ignoreé", CommentKind::Type, "ignoreé"),
        ("# type : int", CommentKind::Plain, "# type : int"),
        ("# types: int", CommentKind::Plain, "# types: int"),
        ("# Type: int", CommentKind::Plain, "# Type: int"),
        ("# mypy: ignore", CommentKind::Plain, "# mypy: ignore"),
    ];
    for (comment, kind, text) in cases {
        assert_eq!(CommentKind::classify(comment), (kind, text), "{comment:?}");
    }
}

#[test]
fn a_comment_ends_before_its_newline() {
    for text in [
        "# type: int\nx",
        "# type: int\r\nx",
        "# type: int\rx",
        "# type: int",
    ] {
        let source = Source::new(text).expect("a source");
        let mut cursor = Cursor::new(&source);
        assert_eq!(scan(&mut cursor), CommentKind::Type, "{text:?}");
        assert_eq!(cursor.position(), 11, "{text:?}");
    }
}
