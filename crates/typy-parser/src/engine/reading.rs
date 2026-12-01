//! Reading tokens as CPython's parser reads them: each token is fetched the first time a rule
//! looks at it, and a keyword, an operator, a soft keyword or a terminal matches by its kind
//! and text.

use typy_lexer::{Operator, Span, Token, TokenKind};

use super::{Mark, Parser, diamond};

impl<'text, Memo> Parser<'text, Memo> {
    /// Returns the position of the next token to read.
    pub(crate) const fn mark(&self) -> Mark {
        self.position
    }

    /// Goes back to `mark`, as a rule does when an alternative fails.
    pub(crate) fn reset(&mut self, mark: Mark) {
        self.position = mark;
    }

    /// Returns the position of the last token fetched, CPython's `p->fill - 1`, where it
    /// places the generic syntax error and the errors of `RAISE_SYNTAX_ERROR`.
    pub(crate) const fn furthest(&self) -> Mark {
        self.furthest
    }

    /// Returns the token at `mark`, the last one, `EndOfFile`, for any later mark.
    pub(crate) fn token_at(&self, mark: Mark) -> Token {
        self.tokens[mark.min(self.tokens.len() - 1)]
    }

    /// Returns the text of `token`.
    pub(crate) fn text(&self, token: Token) -> &'text str {
        &self.text[token.span().start() as usize..token.span().end() as usize]
    }

    /// Returns the tokens, which end with `EndOfFile`.
    pub(crate) fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// Returns how many brackets are open after the token at `mark`.
    pub(crate) fn bracket_depth(&self, mark: Mark) -> u32 {
        self.bracket_depths[mark.min(self.bracket_depths.len() - 1)]
    }

    /// Returns the start token of the innermost f-string or t-string open after the token
    /// at `mark`, in one lookup however long the logical line is.
    pub(crate) fn string_open_after(&self, mark: Mark) -> Option<Token> {
        let open = self.open_strings.get_or_init(|| open_strings(&self.tokens));
        open[mark.min(open.len() - 1)].map(|start| self.tokens[start])
    }

    /// Reads the next token when `wanted` accepts its kind and text.
    pub(crate) fn next_if(
        &mut self,
        wanted: impl FnOnce(TokenKind, &str) -> bool,
    ) -> Option<Token> {
        if self.failed() {
            return None;
        }
        self.fetch_here();
        let token = self.token_at(self.position);
        if !wanted(token.kind(), self.text(token)) {
            return None;
        }
        self.position = self.after(self.position);
        Some(token)
    }

    /// Reads a keyword or an operator written as `literal`, such as `if` or `+=`. `!=` also
    /// reads the `<>` CPython's tokenizer gives after `from __future__ import
    /// barry_as_FLUFL`, as both are its `NOTEQUAL` token.
    pub(crate) fn literal(&mut self, literal: &str) -> Option<Token> {
        self.next_if(|kind, text| match kind {
            TokenKind::Operator(Operator::NotEqual) => literal == "!=",
            TokenKind::Keyword(_) | TokenKind::Operator(_) => text == literal,
            _ => false,
        })
    }

    /// Reads a name that is the soft keyword `word`, such as `match`.
    pub(crate) fn soft_keyword(&mut self, word: &str) -> Option<Token> {
        self.next_if(|kind, text| kind == TokenKind::Name && text == word)
    }

    /// Reads a token of a kind the grammar names in capitals, such as `NAME` or `NEWLINE`.
    pub(crate) fn kind(&mut self, wanted: fn(TokenKind) -> bool) -> Option<Token> {
        self.next_if(|kind, _| wanted(kind))
    }

    /// Returns whether `item` would match here, without reading it: a lookahead.
    pub(crate) fn lookahead(&mut self, item: impl FnOnce(&mut Self) -> bool) -> bool {
        let mark = self.mark();
        let matched = item(self);
        self.reset(mark);
        matched
    }

    /// Fetches the token here when no rule has looked at it yet, as CPython's parser fetches
    /// a token from its tokenizer before it reads the token or a memo there.
    #[inline]
    pub(super) fn fetch_here(&mut self) {
        if self.position >= self.fetched {
            self.fetch();
        }
    }

    /// Fetches the token here, the next one no rule has looked at. Once `barry_as_FLUFL` is
    /// read, the tokenizer gives a `<` that a `>` follows as one `<>`.
    fn fetch(&mut self) {
        let position = self.position;
        self.furthest = position;
        let rest = self.tokens.get(position..).unwrap_or_default();
        if self.barry_as_bdfl
            && let Some((tokens, replaced)) = diamond::join(self.text, rest)
        {
            self.place_joined(position, &tokens, replaced);
        }
        self.fetched = self.after(position);
    }

    /// Puts `tokens` in place of the `replaced` tokens at `position`. A position left over
    /// keeps its token, empty at the end of `tokens`, and is joined to the token before it,
    /// so the positions after it, which a lexical error may name, stay where they are.
    fn place_joined(&mut self, position: Mark, tokens: &[Token], replaced: usize) {
        let end = tokens.last().map_or(0, |token| token.span().end());
        for (offset, slot) in (position..position + replaced).enumerate() {
            let left_over = Token::new(self.tokens[slot].kind(), Span::empty(end));
            self.tokens[slot] = tokens.get(offset).copied().unwrap_or(left_over);
        }
        self.joined
            .extend(position + tokens.len()..position + replaced);
    }

    /// Returns the position after the token at `mark`, past the tokens joined to it.
    #[inline]
    fn after(&self, mark: Mark) -> Mark {
        let mut next = mark + 1;
        // Only `<>` after `barry_as_FLUFL` joins tokens, so the search is rare.
        if self.joined.is_empty() {
            return next;
        }
        while self.joined.binary_search(&next).is_ok() {
            next += 1;
        }
        next
    }
}

/// Returns how many brackets are open after each token.
pub(super) fn bracket_depths(tokens: &[Token]) -> Vec<u32> {
    let mut depth = 0_u32;
    tokens
        .iter()
        .map(|token| {
            if let TokenKind::Operator(operator) = token.kind() {
                if operator.closing_bracket().is_some() {
                    depth += 1;
                } else if is_closing_bracket(operator) {
                    depth = depth.saturating_sub(1);
                }
            }
            depth
        })
        .collect()
}

/// Returns the position of the innermost f-string or t-string open after each token. No
/// string holds the end of a logical line, so none is open after one, and an end with no
/// string open closes none.
pub(super) fn open_strings(tokens: &[Token]) -> Vec<Option<Mark>> {
    let mut open = Vec::new();
    tokens
        .iter()
        .enumerate()
        .map(|(position, token)| {
            match token.kind() {
                TokenKind::FStringStart(..) | TokenKind::TStringStart(..) => open.push(position),
                TokenKind::FStringEnd | TokenKind::TStringEnd => {
                    open.pop();
                }
                TokenKind::Newline | TokenKind::Indent | TokenKind::Dedent => open.clear(),
                _ => {}
            }
            open.last().copied()
        })
        .collect()
}

/// Returns whether `operator` is `)`, `]` or `}`.
const fn is_closing_bracket(operator: Operator) -> bool {
    matches!(
        operator,
        Operator::RightParenthesis | Operator::RightBracket | Operator::RightBrace
    )
}
