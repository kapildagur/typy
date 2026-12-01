//! f-strings and t-strings: literal text and replacement fields (LR 2.5.7, 2.5.8).

#[cfg(test)]
mod tests;

use crate::diagnostics::{Diagnostic, DiagnosticKind};
use crate::source::{Cursor, Span};
use crate::strings::Quotes;

/// Whether an interpolated string is an f-string or a t-string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InterpolatedKind {
    /// A formatted string literal, prefixed with `f`.
    FString,
    /// A template string literal, prefixed with `t` (Python 3.14, PEP 750).
    TString,
}

impl InterpolatedKind {
    /// Returns the prefix letter CPython's messages name the string by.
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Self::FString => 'f',
            Self::TString => 't',
        }
    }
}

/// The most replacement fields open in one another at once; the fourth fails.
const MAX_OPEN_FIELDS: u32 = 3;

/// The most f-strings and t-strings open in one another, as CPython limits them.
pub(crate) const MAX_NESTED_STRINGS: usize = 149;

/// The state of one f-string or t-string the lexer is inside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Interpolation {
    kind: InterpolatedKind,
    quotes: Quotes,
    raw: bool,
    /// The offset of the string's prefix, where CPython reports it unterminated.
    start: u32,
    /// Whether the lexer reads literal text, not the tokens of a replacement field.
    in_literal: bool,
    /// The brackets opened inside this string and still open, the fields' `{` included.
    open_brackets: u32,
    /// The replacement fields open, one inside another's format specification.
    open_fields: u32,
    /// Whether the literal text is a format specification.
    in_format_specifier: bool,
}

/// How a run of literal text ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LiteralEnd {
    /// The closing quotes are next.
    Quotes,
    /// A field's `{` or `}`, or a newline in a format specification, is next, to be read
    /// as Python tokens.
    Field,
    /// A newline or the end of the input ended the string; the diagnostic is reported.
    Unterminated,
}

impl Interpolation {
    pub(crate) const fn new(kind: InterpolatedKind, quotes: Quotes, raw: bool, start: u32) -> Self {
        Self {
            kind,
            quotes,
            raw,
            start,
            in_literal: true,
            open_brackets: 0,
            open_fields: 0,
            in_format_specifier: false,
        }
    }

    pub(crate) const fn kind(&self) -> InterpolatedKind {
        self.kind
    }

    pub(crate) const fn quotes(&self) -> Quotes {
        self.quotes
    }

    pub(crate) const fn in_literal(&self) -> bool {
        self.in_literal
    }

    pub(crate) const fn open_brackets(&self) -> u32 {
        self.open_brackets
    }

    /// Returns the index of the innermost field's `{` among the brackets opened in this string.
    pub(crate) const fn innermost_field(&self) -> u32 {
        self.open_fields.saturating_sub(1)
    }

    /// Returns whether the lexer reads the tokens of a replacement field.
    pub(crate) const fn in_field(&self) -> bool {
        self.open_fields > 0
    }

    /// Returns whether a `:` here starts the format specification of the innermost field:
    /// only the field's own `{` is open.
    pub(crate) const fn colon_starts_format_specifier(&self) -> bool {
        self.in_field() && self.open_brackets == self.open_fields
    }

    /// Returns whether a closing bracket here would close the innermost field's `{`.
    pub(crate) const fn closes_field_brace(&self) -> bool {
        self.in_field() && self.open_brackets == self.open_fields
    }

    /// Switches to the format specification after a field's `:`.
    /// Returns whether the string's prefix holds `r`, so its text decodes no escape.
    pub(crate) const fn is_raw(&self) -> bool {
        self.raw
    }

    pub(crate) fn start_format_specifier(&mut self) {
        self.in_literal = true;
        self.in_format_specifier = true;
    }

    /// Counts a bracket opened inside this string.
    pub(crate) fn open_bracket(&mut self) {
        self.open_brackets += 1;
    }

    /// Counts a bracket closed inside this string; a `}` that closes the innermost field
    /// returns to its literal text.
    ///
    /// The lexer reads a closing bracket in a field only, where this string's `{` is open,
    /// and reports one that does not match that `{` before calling this.
    pub(crate) fn close_bracket(&mut self, closing: char) {
        self.open_brackets = self.open_brackets.saturating_sub(1);
        if closing == '}' && self.in_field() && self.open_brackets == self.open_fields - 1 {
            self.open_fields -= 1;
            self.in_literal = true;
            self.in_format_specifier = false;
        }
    }

    /// Closes every open field and bracket of this string, whose closing quotes come next.
    pub(crate) fn close_fields(&mut self) {
        self.open_fields = 0;
        self.open_brackets = 0;
        self.in_literal = true;
        self.in_format_specifier = false;
    }

    /// Returns to literal text after a `}` that closed nothing, so lexing can go on.
    pub(crate) fn recover_literal(&mut self) {
        self.in_literal = true;
    }

    /// Reads literal text up to the closing quotes, a field, or the end of the string.
    ///
    /// Doubled braces stay in the text, so the run is one token, `{{` and `}}` included.
    pub(crate) fn scan_literal(
        &mut self,
        cursor: &mut Cursor<'_>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> LiteralEnd {
        let mut named_escape = false;
        loop {
            let in_format_specifier = self.in_format_specifier && self.in_field();
            let at_newline = cursor.at_newline();
            if cursor.is_at_end() || (!self.quotes.is_triple() && at_newline) {
                if in_format_specifier && at_newline {
                    // CPython stops here; the field goes on as if the specification ended.
                    let span = Span::empty(cursor.position());
                    diagnostics.push(Diagnostic::new(
                        DiagnosticKind::NewlineInFormatSpecifier(self.kind),
                        span,
                    ));
                    self.leave_literal();
                    return LiteralEnd::Field;
                }
                self.report_unterminated(cursor, diagnostics);
                return LiteralEnd::Unterminated;
            }
            if cursor.rest().starts_with(self.quotes.text()) {
                return LiteralEnd::Quotes;
            }
            match cursor.first() {
                '{' if cursor.second() == '{' && !in_format_specifier => {
                    cursor.bump();
                    cursor.bump();
                }
                '{' => {
                    self.open_field(cursor, diagnostics);
                    return LiteralEnd::Field;
                }
                '}' if named_escape => {
                    named_escape = false;
                    cursor.bump();
                }
                '}' if cursor.second() == '}'
                    && !in_format_specifier
                    && self.open_brackets == 0 =>
                {
                    cursor.bump();
                    cursor.bump();
                }
                '}' => {
                    self.leave_literal();
                    return LiteralEnd::Field;
                }
                '\\' => named_escape |= self.scan_escape(cursor, diagnostics),
                _ => {
                    cursor.bump();
                }
            }
        }
    }

    /// Reads a backslash and what it escapes; returns whether it starts `\N{...}`.
    fn scan_escape(&self, cursor: &mut Cursor<'_>, diagnostics: &mut Vec<Diagnostic>) -> bool {
        cursor.bump();
        match cursor.first() {
            // A brace is never escaped: it still opens or closes a field.
            brace @ ('{' | '}') => {
                if !self.raw {
                    // CPython places the caret on the brace, the last character it read.
                    diagnostics.push(Diagnostic::new(
                        DiagnosticKind::InvalidEscapeBeforeBrace(brace),
                        cursor.next_span(),
                    ));
                }
                false
            }
            'N' if !self.raw => {
                cursor.bump();
                cursor.eat('{')
            }
            _ => {
                if !cursor.eat_newline() {
                    cursor.bump();
                }
                false
            }
        }
    }

    /// Opens a replacement field before its `{`, which is read next as a Python token.
    fn open_field(&mut self, cursor: &Cursor<'_>, diagnostics: &mut Vec<Diagnostic>) {
        self.open_fields += 1;
        if self.open_fields > MAX_OPEN_FIELDS {
            // CPython steps back from the `{` and places the caret before it.
            diagnostics.push(Diagnostic::new(
                DiagnosticKind::ExpressionsNestedTooDeeply(self.kind),
                cursor.previous_span(),
            ));
        }
        self.leave_literal();
    }

    fn leave_literal(&mut self) {
        self.in_literal = false;
        self.in_format_specifier = false;
    }

    fn report_unterminated(&self, cursor: &Cursor<'_>, diagnostics: &mut Vec<Diagnostic>) {
        // At the end the final newline has been read, so the string ended a line before.
        let detected_at_line = if cursor.is_at_end() {
            cursor.line() - 1
        } else {
            cursor.line()
        };
        let kind = DiagnosticKind::UnterminatedInterpolatedString {
            kind: self.kind,
            triple_quoted: self.quotes.is_triple(),
            detected_at_line,
        };
        diagnostics.push(Diagnostic::new(kind, cursor.span_from(self.start)));
    }
}
