//! The state of a parse, which the generated rules read and change (ADR-0026).

mod combinators;
mod diamond;
mod memo;
mod places;
mod reading;
pub(crate) mod terminals;
#[cfg(test)]
mod tests;

use std::cell::OnceCell;

use typy_lexer::{Span, Token};

use crate::ast;
use crate::errors::ErrorClass;

pub(crate) use memo::MarkMap;

/// A position in the tokens, which a rule returns to when an alternative fails.
pub(crate) type Mark = usize;

/// An alternative of a rule: it reads from where the rule is and may set the rule's cut.
pub(crate) type Alternative<Parser, T> = fn(&mut Parser, &mut bool) -> Option<T>;

/// Where a memoized rule keeps its results, in the memo of all the rules.
pub(crate) type MemoTable<Memo, T> = fn(&mut Memo) -> &mut MarkMap<(Option<T>, Mark)>;

/// An error a rule raised: a forced item that did not match, or an action's error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Raised {
    pub(crate) class: ErrorClass,
    pub(crate) message: String,
    pub(crate) span: Span,
}

/// The state of one parse: the tokens, where the parse is, the tokens fetched so far, the
/// memo of the generated rules, which pass it is, and the first error raised.
#[derive(Debug)]
pub(crate) struct Parser<'text, Memo> {
    text: &'text str,
    tokens: Vec<Token>,
    /// How many brackets are open after each token, as CPython's tokens carry it.
    bracket_depths: Vec<u32>,
    /// The position of the innermost f-string or t-string open after each token, built the
    /// first time a rule asks, as few sources need it.
    open_strings: OnceCell<Vec<Option<Mark>>>,
    position: Mark,
    /// The position of the next token CPython's parser fetches from its tokenizer, its
    /// `p->fill`: no rule has looked at this token or any after it yet.
    fetched: Mark,
    /// The position of the last token fetched, `p->fill - 1`, where CPython places the
    /// generic syntax error.
    furthest: Mark,
    /// The positions, in order, whose token CPython's tokenizer joined to the token before
    /// it, such as the `>` of `<>` after `from __future__ import barry_as_FLUFL`; reading
    /// steps over them.
    joined: Vec<Mark>,
    /// How many rules the parse is inside, CPython's `p->level`.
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
        let bracket_depths = reading::bracket_depths(&tokens);
        Self {
            text,
            tokens,
            bracket_depths,
            open_strings: OnceCell::new(),
            position: 0,
            fetched: 0,
            furthest: 0,
            joined: Vec::new(),
            depth: 0,
            memo: Memo::default(),
            invalid_rules: false,
            barry_as_bdfl: false,
            type_ignores: Vec::new(),
            raised: None,
        }
    }

    /// Starts a second pass: back at the first token, with an empty memo. The tokens
    /// fetched stay as they were fetched, as CPython keeps them.
    pub(crate) fn restart(&mut self, invalid_rules: bool) {
        self.position = 0;
        self.memo = Memo::default();
        self.invalid_rules = invalid_rules;
    }
}

impl<'text, Memo> Parser<'text, Memo> {
    /// Returns the source text.
    pub(crate) const fn source(&self) -> &'text str {
        self.text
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
}
