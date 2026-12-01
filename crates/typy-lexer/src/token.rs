//! Tokens: what the lexer gives a parser, one kind and one span each.

#[cfg(test)]
mod tests;

use crate::comments::CommentKind;
use crate::names::Keyword;
use crate::numbers::NumberKind;
use crate::operators::Operator;
use crate::source::Span;
use crate::strings::{Quotes, StringPrefix};

/// A token: its kind and the bytes of the source it covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token {
    kind: TokenKind,
    span: Span,
}

impl Token {
    /// Returns the token of `kind` that covers `span`.
    #[must_use]
    pub const fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// Returns the kind.
    #[must_use]
    pub const fn kind(&self) -> TokenKind {
        self.kind
    }

    /// Returns the bytes the token covers; layout tokens without text have an empty span.
    #[must_use]
    pub const fn span(&self) -> Span {
        self.span
    }
}

/// The kind of a token, one for each token type of CPython 3.15's `tokenize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TokenKind {
    /// An identifier, a soft keyword among them (LR 2.3).
    Name,
    /// A keyword (LR 2.3.1).
    Keyword(Keyword),
    /// A numeric literal (LR 2.6).
    Number(NumberKind),
    /// A string or bytes literal, with its prefix and quotes (LR 2.5).
    String(StringPrefix, Quotes),
    /// The prefix and opening quotes of an f-string.
    FStringStart(StringPrefix, Quotes),
    /// A run of an f-string's literal text, doubled braces included.
    FStringMiddle,
    /// The closing quotes of an f-string.
    FStringEnd,
    /// The prefix and opening quotes of a t-string.
    TStringStart(StringPrefix, Quotes),
    /// A run of a t-string's literal text, doubled braces included.
    TStringMiddle,
    /// The closing quotes of a t-string.
    TStringEnd,
    /// An operator or a delimiter (LR 2.7).
    Operator(Operator),
    /// A comment, up to the end of its line (LR 2.1.3).
    Comment(CommentKind),
    /// The end of a logical line (LR 2.1.1).
    Newline,
    /// A newline that does not end a logical line: on a blank or comment-only line, or
    /// inside brackets.
    NonLogicalNewline,
    /// The start of a more indented block (LR 2.1.8).
    Indent,
    /// The end of an indented block.
    Dedent,
    /// The end of the input.
    EndOfFile,
    /// Text that starts no token, such as `$` or `€`; a diagnostic reports it.
    Unknown,
}

impl TokenKind {
    /// Returns the name of CPython's token type for this kind, as `tokenize` reports it.
    ///
    /// Operators are `OP`, and an unknown token is `ERRORTOKEN`.
    #[must_use]
    pub const fn cpython_name(self) -> &'static str {
        match self {
            Self::Name | Self::Keyword(_) => "NAME",
            Self::Number(_) => "NUMBER",
            Self::String(..) => "STRING",
            Self::FStringStart(..) => "FSTRING_START",
            Self::FStringMiddle => "FSTRING_MIDDLE",
            Self::FStringEnd => "FSTRING_END",
            Self::TStringStart(..) => "TSTRING_START",
            Self::TStringMiddle => "TSTRING_MIDDLE",
            Self::TStringEnd => "TSTRING_END",
            Self::Operator(_) => "OP",
            Self::Comment(_) => "COMMENT",
            Self::Newline => "NEWLINE",
            Self::NonLogicalNewline => "NL",
            Self::Indent => "INDENT",
            Self::Dedent => "DEDENT",
            Self::EndOfFile => "ENDMARKER",
            Self::Unknown => "ERRORTOKEN",
        }
    }

    /// Returns whether a parser skips the token: a comment or a newline inside a logical line.
    #[must_use]
    pub const fn is_trivia(self) -> bool {
        matches!(self, Self::Comment(_) | Self::NonLogicalNewline)
    }
}
