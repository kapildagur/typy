//! The combinators the generated rules call, which hold the control flow of CPython's
//! generated parser: the level of each rule, alternatives, optionals, repetitions,
//! lookaheads, forced items, the memo and left recursion.

use super::{Alternative, MemoTable, Parser};
use crate::errors::ErrorClass;

/// The deepest a parse goes, in rules, as CPython's `MAXSTACK`; a deeper source is refused
/// with CPython's `MemoryError` (SYN-02).
const MAX_DEPTH: usize = 6000;

/// CPython's message for a source nested deeper than `MAX_DEPTH`.
const TOO_DEEP: &str = "Parser stack overflowed - Python source too complex to parse";

impl<Memo> Parser<'_, Memo> {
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

    /// Tries `alternatives` in order from here and returns the first that matches, as a
    /// rule of CPython's parser does; an alternative that fails after its cut, `~`, fails
    /// the rest, and none is tried once an error is raised.
    pub(crate) fn first_of<T>(&mut self, alternatives: &[Alternative<Self, T>]) -> Option<T> {
        let mark = self.mark();
        let mut cut = false;
        for alternative in alternatives {
            let value = alternative(self, &mut cut);
            if value.is_some() {
                return value;
            }
            self.reset(mark);
            // The rule's level checked for an error before the first alternative.
            if cut || self.failed() {
                return None;
            }
        }
        None
    }

    /// Reads `item` if it matches here: `[e]` or `e?`, which always matches.
    pub(crate) fn optional<T>(&mut self, item: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let mark = self.mark();
        let value = item(self);
        if value.is_none() {
            self.reset(mark);
        }
        value
    }

    /// Reads `item` as many times as it matches: `e*`.
    pub(crate) fn repeat0<T>(&mut self, mut item: impl FnMut(&mut Self) -> Option<T>) -> Vec<T> {
        let mut values = Vec::new();
        loop {
            let mark = self.mark();
            let Some(value) = item(self) else {
                self.reset(mark);
                return values;
            };
            values.push(value);
        }
    }

    /// Reads `item` once or more: `e+`, which fails once an error is raised, as CPython's
    /// loop does.
    pub(crate) fn repeat1<T>(
        &mut self,
        item: impl FnMut(&mut Self) -> Option<T>,
    ) -> Option<Vec<T>> {
        let values = self.repeat0(item);
        (!values.is_empty() && !self.failed()).then_some(values)
    }

    /// Reads `item` once or more, with `separator` between: `s.e+`. The elements after the
    /// first are read one level deeper, as in CPython's loop.
    pub(crate) fn gather<T, S>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Option<T>,
        mut separator: impl FnMut(&mut Self) -> Option<S>,
    ) -> Option<Vec<T>> {
        let mut values = vec![item(self)?];
        let rest = self
            .nested(|parser| parser.repeat0(|parser| separator(parser).and_then(|_| item(parser))));
        values.extend(rest);
        Some(values)
    }

    /// Matches where `item` would: `&e`.
    pub(crate) fn followed_by(&mut self, item: impl FnOnce(&mut Self) -> bool) -> Option<()> {
        self.lookahead(item).then_some(())
    }

    /// Matches where `item` would not: `!e`.
    pub(crate) fn not_followed_by(&mut self, item: impl FnOnce(&mut Self) -> bool) -> Option<()> {
        (!self.lookahead(item)).then_some(())
    }

    /// Matches in the second pass only, where an alternative that is a lone `invalid_` rule
    /// runs.
    pub(crate) const fn second_pass(&self) -> Option<()> {
        if self.invalid_rules { Some(()) } else { None }
    }

    /// Reads `item`, which must match: `&&e`, which the grammar writes for a token, and which
    /// raises `expected 'e'` at the next token where it does not, as CPython places it.
    pub(crate) fn forced<T>(
        &mut self,
        item: impl FnOnce(&mut Self) -> Option<T>,
        expected: &str,
    ) -> Option<T> {
        let value = item(self);
        if value.is_none() {
            let span = self.token_place(self.mark());
            self.raise(format!("expected '{expected}'"), span);
        }
        value
    }

    /// Runs `body` with the `invalid_` rules off beneath it, as a rule named
    /// `..._without_invalid` does in CPython's parser.
    pub(crate) fn without_invalid<T>(&mut self, body: fn(&mut Self) -> Option<T>) -> Option<T> {
        let invalid_rules = std::mem::replace(&mut self.invalid_rules, false);
        let value = body(self);
        self.invalid_rules = invalid_rules;
        value
    }

    /// Runs `body` once at each position, keeping its result in `table` for the next call
    /// there: a rule marked `(memo)`. The token here is fetched first, as CPython looks for
    /// the memo on it.
    pub(crate) fn memoized<T: Clone>(
        &mut self,
        table: MemoTable<Memo, T>,
        body: fn(&mut Self) -> Option<T>,
    ) -> Option<T> {
        self.fetch_here();
        let mark = self.mark();
        if let Some((value, end)) = table(&mut self.memo).get(&mark).cloned() {
            self.reset(end);
            return value;
        }
        let value = body(self);
        let end = self.mark();
        table(&mut self.memo).insert(mark, (value.clone(), end));
        value
    }

    /// Parses a left-recursive rule by growing a seed, as CPython does: the recursive call
    /// fails first, then each match is fed back while it grows. The body is one level
    /// deeper, as CPython's `_raw` function is, and an error raised in it fails the rule.
    pub(crate) fn grow<T: Clone>(
        &mut self,
        table: MemoTable<Memo, T>,
        body: fn(&mut Self) -> Option<T>,
    ) -> Option<T> {
        self.fetch_here();
        let mark = self.mark();
        if let Some((value, end)) = table(&mut self.memo).get(&mark).cloned() {
            self.reset(end);
            return value;
        }
        table(&mut self.memo).insert(mark, (None, mark));
        let mut best = None;
        let mut best_end = mark;
        loop {
            self.reset(mark);
            let value = self.nested(body);
            if self.failed() {
                return None;
            }
            let end = self.mark();
            if value.is_none() || end <= best_end {
                break;
            }
            best = value;
            best_end = end;
            table(&mut self.memo).insert(mark, (best.clone(), best_end));
        }
        self.reset(best_end);
        best
    }
}
