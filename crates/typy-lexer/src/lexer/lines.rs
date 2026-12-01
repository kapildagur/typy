//! Line structure: indentation, newlines, line joins and the end of the input (LR 2.1).

use super::Lexer;
use crate::diagnostics::DiagnosticKind;
use crate::layout;
use crate::source::Span;
use crate::token::TokenKind;

impl Lexer<'_> {
    /// Measures the indentation of a logical line and opens or closes blocks (LR 2.1.8).
    ///
    /// A blank or comment-only line, and a line inside brackets, changes no block.
    pub(super) fn line_start(&mut self) {
        let line_start = self.cursor.position();
        let measured = layout::measure(&mut self.cursor);
        if let Some((kind, span)) = measured.problem {
            self.report(kind, span);
        }
        let blank = matches!(self.cursor.first(), '#' | '\n' | '\r');
        if blank || !self.brackets.is_empty() {
            return;
        }
        let change = self.indentation.apply(measured.indentation);
        let indentation_span = self.cursor.span_from(line_start);
        if let Some(problem) = change.problem {
            // CPython reads to the end of the line before it reports a dedent to an unknown
            // column, so its caret stands there; its other indentation errors start the line.
            let span = if problem == DiagnosticKind::InconsistentDedent {
                Span::empty(self.cursor.end_of_line())
            } else {
                indentation_span
            };
            self.report(problem, span);
        }
        if change.indent {
            self.push(TokenKind::Indent, indentation_span);
        }
        let here = Span::empty(self.cursor.position());
        for _ in 0..change.dedents {
            self.push(TokenKind::Dedent, here);
        }
    }

    /// Reads a newline: the end of a logical line, or a non-logical one inside brackets or
    /// after a blank or comment-only line.
    pub(super) fn newline(&mut self, start: u32) {
        self.cursor.eat_newline();
        self.at_line_start = true;
        let span = self.cursor.span_from(start);
        if self.line_has_tokens && self.brackets.is_empty() {
            self.push(TokenKind::Newline, span);
            self.line_has_tokens = false;
        } else {
            self.push(TokenKind::NonLogicalNewline, span);
        }
    }

    /// Reads a backslash that joins the next line to this one (LR 2.1.5).
    pub(super) fn join_lines(&mut self, start: u32) {
        if let Err((kind, span)) = layout::join_lines(&mut self.cursor) {
            if kind == DiagnosticKind::UnexpectedCharacterAfterLineContinuation {
                self.push(TokenKind::Unknown, Span::new(start, start + 1));
            }
            self.report(kind, span);
        }
    }

    /// Ends the input: the innermost unclosed bracket is reported, every block closed.
    pub(super) fn end_of_input(&mut self) {
        let here = Span::empty(self.cursor.position());
        if let Some(bracket) = self.brackets.innermost() {
            self.report(
                DiagnosticKind::UnclosedBracket(bracket.character),
                bracket.span,
            );
            self.brackets.clear();
        }
        self.interpolations.clear();
        if self.line_has_tokens {
            self.push(TokenKind::Newline, here);
            self.line_has_tokens = false;
        }
        for _ in 0..self.indentation.close_all() {
            self.push(TokenKind::Dedent, here);
        }
        self.push(TokenKind::EndOfFile, here);
        let literal_errors = std::mem::take(&mut self.literal_errors);
        self.diagnostics.extend(literal_errors);
        self.finished = true;
    }
}
