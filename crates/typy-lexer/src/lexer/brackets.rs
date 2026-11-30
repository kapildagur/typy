//! Operators and brackets, and the fields of f-strings that brackets open and close.

use super::Lexer;
use crate::diagnostics::DiagnosticKind;
use crate::layout::{self, OpenBracket};
use crate::names;
use crate::operators::{self, Operator};
use crate::source::Span;
use crate::token::TokenKind;

impl Lexer<'_> {
    /// Reads an operator or a delimiter, or a character that starts no token.
    pub(super) fn operator_or_unknown(&mut self, start: u32) {
        let character = self.cursor.first();
        if character == ':'
            && let Some(interpolation) = self.interpolations.last_mut()
            && interpolation.colon_starts_format_specifier()
        {
            self.cursor.bump();
            interpolation.start_format_specifier();
            self.push(
                TokenKind::Operator(Operator::Colon),
                self.cursor.span_from(start),
            );
            return;
        }
        if let Some(operator) = operators::scan(&mut self.cursor) {
            let span = self.cursor.span_from(start);
            match operator {
                Operator::LeftParenthesis | Operator::LeftBracket | Operator::LeftBrace => {
                    self.open_bracket(character, span);
                }
                Operator::RightParenthesis | Operator::RightBracket | Operator::RightBrace => {
                    self.close_bracket(character, span);
                }
                _ => {}
            }
            self.push(TokenKind::Operator(operator), span);
            return;
        }
        self.cursor.bump();
        let span = self.cursor.span_from(start);
        self.push(TokenKind::Unknown, span);
        let kind = if names::is_printable(character) {
            DiagnosticKind::InvalidSyntax
        } else {
            DiagnosticKind::InvalidNonPrintableCharacter(character)
        };
        self.report(kind, span);
    }

    fn open_bracket(&mut self, character: char, span: Span) {
        let bracket = OpenBracket {
            character,
            span,
            line: self.cursor.line(),
        };
        match self.brackets.open(bracket) {
            Ok(()) => {
                if let Some(interpolation) = self.interpolations.last_mut() {
                    interpolation.open_bracket();
                }
            }
            Err(kind) => self.report(kind, span),
        }
    }

    fn close_bracket(&mut self, closing: char, span: Span) {
        if let Some(interpolation) = self.interpolations.last_mut()
            && closing == '}'
            && interpolation.open_brackets() == 0
        {
            let kind = DiagnosticKind::SingleClosingBrace(interpolation.kind());
            interpolation.recover_literal();
            self.report(kind, span);
            return;
        }
        let Some(opening) = self.brackets.innermost() else {
            self.report(DiagnosticKind::UnmatchedBracket(closing), span);
            return;
        };
        if layout::closing_of(opening.character) != closing {
            if let Some(interpolation) = self.interpolations.last()
                && opening.character == '{'
                && interpolation.closes_field_brace()
            {
                let kind = DiagnosticKind::UnmatchedInInterpolation {
                    kind: interpolation.kind(),
                    bracket: closing,
                };
                self.report(kind, span);
                return;
            }
            let opening_line = Some(opening.line).filter(|&line| line != self.cursor.line());
            let kind = DiagnosticKind::MismatchedBracket {
                closing,
                opening: opening.character,
                opening_line,
            };
            self.report(kind, span);
        }
        self.brackets.close();
        if let Some(interpolation) = self.interpolations.last_mut() {
            interpolation.close_bracket(closing);
        }
    }
}
