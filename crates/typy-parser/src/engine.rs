//! The state of a parse, which the generated rules read and change (ADR-0026).

mod combinators;
mod memo;
#[cfg(test)]
mod tests;

use typy_lexer::{Operator, Span, Token, TokenKind};

use crate::ast;
use crate::errors::ErrorClass;

pub(crate) use memo::MarkMap;

/// A position in the tokens, which a rule returns to when an alternative fails.
pub(crate) type Mark = usize;

/// An alternative of a rule: it reads from where the rule is and may set the rule's cut.
pub(crate) type Alternative<Parser, T> = fn(&mut Parser, &mut bool) -> Option<T>;

/// Where a memoized rule keeps its results, in the memo of all the rules.
pub(crate) type MemoTable<Memo, T> = fn(&mut Memo) -> &mut MarkMap<(Option<T>, Mark)>;

/// The deepest a parse goes, in rules, as CPython's `MAXSTACK`; a deeper source is refused
/// with CPython's `MemoryError` (SYN-02).
pub(crate) const MAX_DEPTH: usize = 6000;

/// CPython's message for a source nested deeper than `MAX_DEPTH`.
pub(crate) const TOO_DEEP: &str = "Parser stack overflowed - Python source too complex to parse";

/// An error a rule raised: a forced item that did not match, or an action's error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Raised {
    pub(crate) class: ErrorClass,
    pub(crate) message: String,
    pub(crate) span: Span,
}

/// The state of one parse: the tokens, where the parse is, the furthest it got, the memo
/// of the generated rules, which pass it is, and the first error raised.
#[derive(Debug)]
pub(crate) struct Parser<'text, Memo> {
    text: &'text str,
    tokens: Vec<Token>,
    /// How many brackets are open after each token, as CPython's tokens carry it.
    bracket_depths: Vec<u32>,
    position: Mark,
    furthest: Mark,
    depth: usize,
    pub(crate) memo: Memo,
    /// Whether the `invalid_` rules run: false in the first pass, true in the second.
    pub(crate) invalid_rules: bool,
    /// Whether `from __future__ import barry_as_FLUFL` was read, after which `<>` is the
    /// inequality operator and `!=` an error, as in CPython.
    pub(crate) barry_as_bdfl: bool,
    /// The `type: ignore` comments the module lists, when type comments are parsed.
    pub(crate) type_ignores: Vec<ast::TypeIgnore>,
    raised: Option<Raised>,
}

impl<'text, Memo: Default> Parser<'text, Memo> {
    /// Returns a parser at the first of `tokens`, which end with `EndOfFile`.
    pub(crate) fn new(text: &'text str, tokens: Vec<Token>) -> Self {
        let bracket_depths = bracket_depths(text, &tokens);
        Self {
            text,
            tokens,
            bracket_depths,
            position: 0,
            furthest: 0,
            depth: 0,
            memo: Memo::default(),
            invalid_rules: false,
            barry_as_bdfl: false,
            type_ignores: Vec::new(),
            raised: None,
        }
    }

    /// Starts a second pass: back at the first token, with an empty memo.
    pub(crate) fn restart(&mut self, invalid_rules: bool) {
        self.position = 0;
        self.memo = Memo::default();
        self.invalid_rules = invalid_rules;
    }
}

impl<'text, Memo> Parser<'text, Memo> {
    pub(crate) const fn mark(&self) -> Mark {
        self.position
    }

    pub(crate) fn reset(&mut self, mark: Mark) {
        self.position = mark;
    }

    /// Returns the furthest position a token was looked at, where CPython places the
    /// generic syntax error.
    pub(crate) const fn furthest(&self) -> Mark {
        self.furthest
    }

    /// Returns the token at `mark`, the last one, `EndOfFile`, for any later mark.
    pub(crate) fn token_at(&self, mark: Mark) -> Token {
        self.tokens[mark.min(self.tokens.len() - 1)]
    }

    /// Returns the source text.
    pub(crate) const fn source(&self) -> &'text str {
        self.text
    }

    /// Returns how many brackets are open after the token at `mark`.
    pub(crate) fn bracket_depth(&self, mark: Mark) -> u32 {
        self.bracket_depths[mark.min(self.bracket_depths.len() - 1)]
    }

    /// Returns the line, from 1, that the byte at `offset` is on.
    pub(crate) fn line_number(&self, offset: u32) -> u32 {
        let bytes = self.text.as_bytes();
        let ends = bytes[..offset as usize]
            .iter()
            .enumerate()
            .filter(|&(index, &byte)| {
                byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n'))
            })
            .count();
        u32::try_from(ends).map_or(u32::MAX, |ends| ends + 1)
    }

    /// Returns where CPython places an error raised at the token at `mark`: the token, or
    /// for an `INDENT` or a `DEDENT`, which has no column of its own in CPython's parser,
    /// the character before where the tokenizer stands, with no end. Standing at the start
    /// of a line it has read, CPython gives that line and no column, and the error is empty
    /// there; at the end of the input it stands on the last line.
    pub(crate) fn error_span(&self, mark: Mark) -> Span {
        let token = self.token_at(mark);
        if !matches!(token.kind(), TokenKind::Indent | TokenKind::Dedent) {
            return token.span();
        }
        let standing = token.span().end() as usize;
        if self.text[..standing].ends_with(['\n', '\r']) && standing < self.text.len() {
            return Span::empty(token.span().end());
        }
        let previous = self.text[..standing]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index);
        Span::empty(u32::try_from(previous).unwrap_or(token.span().end()))
    }

    /// Returns the text of `token`.
    pub(crate) fn text(&self, token: Token) -> &'text str {
        &self.text[token.span().start() as usize..token.span().end() as usize]
    }

    /// Returns the tokens, which end with `EndOfFile`.
    pub(crate) fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// Runs `body` one level deeper, as CPython counts each rule it enters: nothing runs
    /// once an error is raised, and past `MAX_DEPTH` the parse stops with CPython's error.
    pub(crate) fn nested<T: Default>(&mut self, body: impl FnOnce(&mut Self) -> T) -> T {
        if self.failed() {
            return T::default();
        }
        if self.depth == MAX_DEPTH {
            let span = self.token_at(self.position).span();
            self.raise_class(ErrorClass::MemoryError, TOO_DEEP, span);
            return T::default();
        }
        self.depth += 1;
        let value = body(self);
        self.depth -= 1;
        value
    }

    /// Reads the next token when `wanted` accepts its kind and text.
    pub(crate) fn next_if(
        &mut self,
        wanted: impl FnOnce(TokenKind, &str) -> bool,
    ) -> Option<Token> {
        if self.failed() {
            return None;
        }
        let token = self.token_at(self.position);
        self.furthest = self.furthest.max(self.position);
        if !wanted(token.kind(), self.text(token)) {
            return None;
        }
        self.position += 1;
        Some(token)
    }

    /// Reads a keyword or an operator written as `literal`, such as `if` or `+=`. After
    /// `from __future__ import barry_as_FLUFL`, `!=` also reads `<>`, as CPython's
    /// tokenizer then gives it as one token.
    pub(crate) fn literal(&mut self, literal: &str) -> Option<Token> {
        if literal == "!="
            && self.barry_as_bdfl
            && let Some(token) = self.diamond()
        {
            return Some(token);
        }
        self.next_if(|kind, text| {
            matches!(kind, TokenKind::Keyword(_) | TokenKind::Operator(_)) && text == literal
        })
    }

    /// Reads `<` and `>` written together as one `<>` token.
    fn diamond(&mut self) -> Option<Token> {
        let less = self.token_at(self.position);
        let greater = self.token_at(self.position + 1);
        let together = self.text(less) == "<"
            && self.text(greater) == ">"
            && less.span().end() == greater.span().start();
        if !together || self.failed() {
            return None;
        }
        self.furthest = self.furthest.max(self.position + 1);
        self.position += 2;
        let span = Span::new(less.span().start(), greater.span().end());
        Some(Token::new(TokenKind::Operator(Operator::NotEqual), span))
    }

    /// Reads a name that is the soft keyword `word`, such as `match`.
    pub(crate) fn soft_keyword(&mut self, word: &str) -> Option<Token> {
        self.next_if(|kind, text| kind == TokenKind::Name && text == word)
    }

    /// Reads a token of a kind the grammar names in capitals, such as `NAME` or `NEWLINE`.
    pub(crate) fn kind(&mut self, wanted: fn(TokenKind) -> bool) -> Option<Token> {
        self.next_if(|kind, _| wanted(kind))
    }

    /// Returns the span from the token at `start` to the end of the last token read, as
    /// CPython places a node from its first item to its last: a `NEWLINE`, `INDENT`,
    /// `DEDENT` or `ENDMARKER` at the end is not part of it.
    pub(crate) fn span_from(&self, start: Mark) -> Span {
        let first = self.token_at(start).span();
        let last = self.tokens[..self.position.min(self.tokens.len())]
            .iter()
            .rev()
            .find(|token| {
                !matches!(
                    token.kind(),
                    TokenKind::Newline
                        | TokenKind::Indent
                        | TokenKind::Dedent
                        | TokenKind::EndOfFile
                )
            });
        match last {
            Some(last) if self.position > start && last.span().end() >= first.start() => {
                Span::new(first.start(), last.span().end())
            }
            _ => Span::empty(first.start()),
        }
    }

    /// Records a `SyntaxError`; a later error is not kept, as the first stops the parse.
    pub(crate) fn raise(&mut self, message: impl Into<String>, span: Span) {
        self.raise_class(ErrorClass::SyntaxError, message, span);
    }

    /// Records the first error, of `class`.
    pub(crate) fn raise_class(
        &mut self,
        class: ErrorClass,
        message: impl Into<String>,
        span: Span,
    ) {
        if self.raised.is_none() {
            self.raised = Some(Raised {
                class,
                message: message.into(),
                span,
            });
        }
    }

    /// Returns whether an error was raised, after which every rule fails at once.
    pub(crate) const fn failed(&self) -> bool {
        self.raised.is_some()
    }

    /// Returns the error raised, if any.
    pub(crate) fn take_raised(&mut self) -> Option<Raised> {
        self.raised.take()
    }

    /// Returns whether `item` would match here, without reading it: a lookahead.
    pub(crate) fn lookahead(&mut self, item: impl FnOnce(&mut Self) -> bool) -> bool {
        let mark = self.mark();
        let matched = item(self);
        self.reset(mark);
        matched
    }
}

/// Whether a token kind is the grammar's terminal of that name.
pub(crate) mod terminals {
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
}

/// Returns how many brackets are open after each token.
fn bracket_depths(text: &str, tokens: &[Token]) -> Vec<u32> {
    let mut depth = 0_u32;
    tokens
        .iter()
        .map(|token| {
            if matches!(token.kind(), TokenKind::Operator(_)) {
                match &text[token.span().start() as usize..token.span().end() as usize] {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            depth
        })
        .collect()
}
