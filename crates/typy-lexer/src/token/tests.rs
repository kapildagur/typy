//! Tests of tokens and their kinds.

use super::{Token, TokenKind};
use crate::comments::CommentKind;
use crate::names::Keyword;
use crate::numbers::NumberKind;
use crate::operators::Operator;
use crate::source::Span;
use crate::strings::{Quotes, StringPrefix};

#[test]
fn each_kind_has_the_name_of_cpythons_token_type() {
    let prefix = StringPrefix::default();
    let cases = [
        (TokenKind::Name, "NAME"),
        (TokenKind::Keyword(Keyword::If), "NAME"),
        (TokenKind::Number(NumberKind::Float), "NUMBER"),
        (TokenKind::String(prefix, Quotes::Single), "STRING"),
        (
            TokenKind::FStringStart(prefix, Quotes::Double),
            "FSTRING_START",
        ),
        (TokenKind::FStringMiddle, "FSTRING_MIDDLE"),
        (TokenKind::FStringEnd, "FSTRING_END"),
        (
            TokenKind::TStringStart(prefix, Quotes::Double),
            "TSTRING_START",
        ),
        (TokenKind::TStringMiddle, "TSTRING_MIDDLE"),
        (TokenKind::TStringEnd, "TSTRING_END"),
        (TokenKind::Operator(Operator::Arrow), "OP"),
        (TokenKind::Comment(CommentKind::TypeIgnore), "COMMENT"),
        (TokenKind::Newline, "NEWLINE"),
        (TokenKind::NonLogicalNewline, "NL"),
        (TokenKind::Indent, "INDENT"),
        (TokenKind::Dedent, "DEDENT"),
        (TokenKind::EndOfFile, "ENDMARKER"),
        (TokenKind::Unknown, "ERRORTOKEN"),
    ];
    for (kind, name) in cases {
        assert_eq!(kind.cpython_name(), name, "{kind:?}");
    }
}

#[test]
fn only_comments_and_non_logical_newlines_are_trivia() {
    assert!(TokenKind::Comment(CommentKind::Plain).is_trivia());
    assert!(TokenKind::NonLogicalNewline.is_trivia());
    for kind in [
        TokenKind::Newline,
        TokenKind::Name,
        TokenKind::Indent,
        TokenKind::EndOfFile,
    ] {
        assert!(!kind.is_trivia(), "{kind:?}");
    }
}

#[test]
fn a_token_reports_its_kind_and_span() {
    let token = Token::new(TokenKind::Name, Span::new(1, 4));
    assert_eq!(
        (token.kind(), token.span()),
        (TokenKind::Name, Span::new(1, 4))
    );
}
