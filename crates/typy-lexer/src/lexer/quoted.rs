//! Quoted literals: strings, f-strings and t-strings (LR 2.5).

use super::Lexer;
use crate::diagnostics::{Diagnostic, DiagnosticKind, Severity};
use crate::interpolation::{InterpolatedKind, Interpolation, LiteralEnd, MAX_NESTED_STRINGS};
use crate::source::{Cursor, Span};
use crate::strings::{self, Quotes, StringEnd, StringPrefix};
use crate::token::TokenKind;

impl<'text> Lexer<'text> {
    /// Reads literal text of the innermost f-string or t-string, taken off the stack, and its
    /// end; the string goes back on the stack unless it ended.
    pub(super) fn interpolated_literal(&mut self, mut interpolation: Interpolation) {
        let start = self.cursor.position();
        let end = interpolation.scan_literal(&mut self.cursor, &mut self.diagnostics);
        let kind = interpolation.kind();
        if self.cursor.position() > start {
            let middle = match kind {
                InterpolatedKind::FString => TokenKind::FStringMiddle,
                InterpolatedKind::TString => TokenKind::TStringMiddle,
            };
            self.push(middle, self.cursor.span_from(start));
            let text = self.cursor.text_from(start);
            if !interpolation.is_raw() && text.contains('\\') {
                let decoded = strings::decode_interpolated_text(text, start, false);
                self.report_decoded(decoded.into_parts().1);
            }
        }
        match end {
            LiteralEnd::Quotes => {
                let quotes_start = self.cursor.position();
                for _ in 0..interpolation.quotes().text().len() {
                    self.cursor.bump();
                }
                let end_kind = match kind {
                    InterpolatedKind::FString => TokenKind::FStringEnd,
                    InterpolatedKind::TString => TokenKind::TStringEnd,
                };
                self.push(end_kind, self.cursor.span_from(quotes_start));
            }
            LiteralEnd::Field => self.interpolations.push(interpolation),
            LiteralEnd::Unterminated => {
                self.brackets.close_innermost(interpolation.open_brackets());
            }
        }
    }

    /// Reads a string or bytes literal whose prefix, if any, the cursor has read.
    pub(super) fn string(&mut self, start: u32, prefix: StringPrefix) {
        let at_quote = self.cursor.clone();
        let quotes = Quotes::scan_opening(&mut self.cursor);
        let end = strings::scan_body(&mut self.cursor, quotes);
        if let StringEnd::Unterminated(kind) = end {
            if self.closes_enclosing_interpolation(&at_quote, quotes, prefix) {
                self.cursor = at_quote;
                return;
            }
            self.report(kind, self.cursor.span_from(start));
        }
        self.push(
            TokenKind::String(prefix, quotes),
            self.cursor.span_from(start),
        );
        let text = self.cursor.text_from(start);
        let escapes = !prefix.is_raw() && text.contains('\\');
        let non_ascii_bytes = prefix.is_bytes() && !text.is_ascii();
        if matches!(end, StringEnd::Closed) && (escapes || non_ascii_bytes) {
            let decoded = strings::decode_string(text, start);
            self.report_decoded(decoded.into_parts().1);
        }
    }

    /// Reports what decoding a literal found: a warning in the order found, an error after
    /// the tokenizer's errors, as CPython reports it (DIA-14).
    fn report_decoded(&mut self, diagnostics: Vec<Diagnostic>) {
        for diagnostic in diagnostics {
            if diagnostic.severity() == Severity::Error {
                self.literal_errors.push(diagnostic);
            } else {
                self.diagnostics.push(diagnostic);
            }
        }
    }

    /// Returns whether an unterminated string's quotes are those of the f-string or t-string
    /// whose field it is in, so the quote was meant to end that string and a `}` is missing.
    ///
    /// The fields are then closed, and the quote is read again as the string's end.
    fn closes_enclosing_interpolation(
        &mut self,
        at_quote: &Cursor<'text>,
        quotes: Quotes,
        prefix: StringPrefix,
    ) -> bool {
        let Some(interpolation) = self.interpolations.last_mut() else {
            return false;
        };
        if interpolation.quotes() != quotes || prefix != StringPrefix::default() {
            return false;
        }
        let kind = interpolation.kind();
        let open_brackets = interpolation.open_brackets();
        let innermost_field = interpolation.innermost_field();
        interpolation.close_fields();
        let field_brace = self.brackets.opened_inside(open_brackets, innermost_field);
        let opening_line = field_brace
            .map(|brace| brace.line)
            .filter(|&line| line != at_quote.line());
        let quote = at_quote.position();
        self.report(
            DiagnosticKind::ExpectingClosingBrace { kind, opening_line },
            Span::new(quote, quote + 1),
        );
        self.brackets.close_innermost(open_brackets);
        true
    }

    /// Reads the prefix's quotes of an f-string or t-string and enters its literal text.
    pub(super) fn start_interpolation(&mut self, start: u32, prefix: StringPrefix) {
        let quotes = Quotes::scan_opening(&mut self.cursor);
        let span = self.cursor.span_from(start);
        if self.interpolations.len() >= MAX_NESTED_STRINGS {
            self.report(DiagnosticKind::TooManyNestedInterpolatedStrings, span);
        }
        let (kind, token) = if prefix.is_formatted() {
            (
                InterpolatedKind::FString,
                TokenKind::FStringStart(prefix, quotes),
            )
        } else {
            (
                InterpolatedKind::TString,
                TokenKind::TStringStart(prefix, quotes),
            )
        };
        self.push(token, span);
        self.interpolations
            .push(Interpolation::new(kind, quotes, prefix.is_raw(), start));
    }
}
