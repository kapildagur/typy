//! The grammar's terminals in capitals, such as `NAME` and `NEWLINE`: whether a token kind is
//! the terminal of that name.

use typy_lexer::{CommentKind, TokenKind};

pub(crate) const fn name(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Name)
}

pub(crate) const fn number(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Number(_))
}

pub(crate) const fn string(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::String(..))
}

pub(crate) const fn newline(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Newline)
}

pub(crate) const fn indent(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Indent)
}

pub(crate) const fn dedent(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Dedent)
}

pub(crate) const fn end_marker(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::EndOfFile)
}

/// A type comment; a type ignore is no token of the grammar (SYN-06).
pub(crate) const fn type_comment(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Comment(CommentKind::Type))
}

pub(crate) const fn fstring_start(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::FStringStart(..))
}

pub(crate) const fn fstring_middle(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::FStringMiddle)
}

pub(crate) const fn fstring_end(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::FStringEnd)
}

pub(crate) const fn tstring_start(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::TStringStart(..))
}

pub(crate) const fn tstring_middle(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::TStringMiddle)
}

pub(crate) const fn tstring_end(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::TStringEnd)
}
