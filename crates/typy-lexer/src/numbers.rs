//! Numeric literals: integers, floating-point and imaginary numbers (LR 2.6).

mod integer;
mod value;

#[cfg(test)]
mod tests;

pub use integer::Integer;
pub use value::{Number, decode_number};

use crate::diagnostics::{Diagnostic, DiagnosticKind, LiteralForm};
use crate::source::{Cursor, Span};

/// The kind of value a numeric literal denotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NumberKind {
    /// An integer in any base, such as `0x_ff`.
    Integer,
    /// A floating-point number, such as `1.5e-3`.
    Float,
    /// An imaginary number, such as `2j`.
    Imaginary,
}

/// Reads a numeric literal at the cursor, which stands on a digit or on a `.` before a digit.
pub(crate) fn scan(cursor: &mut Cursor<'_>, diagnostics: &mut Vec<Diagnostic>) -> NumberKind {
    let mut scanner = Scanner {
        start: cursor.position(),
        kind: NumberKind::Integer,
        cursor,
        diagnostics,
    };
    if scanner.number().is_err() {
        scanner
            .cursor
            .eat_while(|character| character.is_ascii_alphanumeric() || character == '_');
    }
    scanner.kind
}

/// A marker that a diagnostic was reported, which ends the literal.
struct Reported;

/// The outcome of one step of reading a literal.
type Step = Result<(), Reported>;

/// The state of reading one literal.
struct Scanner<'cursor, 'text> {
    start: u32,
    kind: NumberKind,
    cursor: &'cursor mut Cursor<'text>,
    diagnostics: &'cursor mut Vec<Diagnostic>,
}

impl Scanner<'_, '_> {
    fn number(&mut self) -> Step {
        if self.cursor.eat('.') {
            return self.fraction();
        }
        if self.cursor.first() == '0' {
            return match self.cursor.second() {
                'x' | 'X' => self.radix(Radix::Hexadecimal),
                'o' | 'O' => self.radix(Radix::Octal),
                'b' | 'B' => self.radix(Radix::Binary),
                _ => self.zeros(),
            };
        }
        self.decimal_tail()?;
        self.after_integer_part()
    }

    /// Reads `0x`, `0o` or `0b` and its digits, each `_` before a digit.
    fn radix(&mut self, radix: Radix) -> Step {
        self.cursor.bump();
        self.cursor.bump();
        loop {
            self.cursor.eat('_');
            let character = self.cursor.first();
            if !radix.has_digit(character) {
                return Err(self.bad_digit(radix, character));
            }
            self.cursor.eat_while(|next| radix.has_digit(next));
            if self.cursor.first() != '_' {
                break;
            }
        }
        let character = self.cursor.first();
        if radix != Radix::Hexadecimal && character.is_ascii_digit() {
            return Err(self.bad_digit(radix, character));
        }
        self.verify_end(radix.form())
    }

    /// Reports a character where a digit of `radix` was expected.
    fn bad_digit(&mut self, radix: Radix, character: char) -> Reported {
        let form = radix.form();
        if radix != Radix::Hexadecimal && character.is_ascii_digit() {
            return self.report_here(DiagnosticKind::InvalidDigit {
                digit: character,
                form,
            });
        }
        self.report_before(DiagnosticKind::InvalidLiteral(form))
    }

    /// Reads a decimal literal that starts with `0`: zeros, a float, or a refused `012`.
    fn zeros(&mut self) -> Step {
        self.cursor.bump();
        loop {
            if self.cursor.eat('_') && !self.cursor.first().is_ascii_digit() {
                return Err(
                    self.report_before(DiagnosticKind::InvalidLiteral(LiteralForm::Decimal))
                );
            }
            if !self.cursor.eat('0') {
                break;
            }
        }
        let zeros_end = self.cursor.position();
        let nonzero = self.cursor.first().is_ascii_digit();
        if nonzero {
            self.decimal_tail()?;
        }
        if matches!(self.cursor.first(), '.' | 'e' | 'E' | 'j' | 'J') {
            return self.after_integer_part();
        }
        if nonzero {
            let span = Span::new(self.start, zeros_end);
            return Err(self.report(DiagnosticKind::LeadingZeros, span));
        }
        self.verify_end(LiteralForm::Decimal)
    }

    /// Reads what may follow the digits of an integer: a fraction, an exponent or a `j`.
    fn after_integer_part(&mut self) -> Step {
        if self.cursor.eat('.') {
            return self.fraction();
        }
        self.exponent_and_imaginary()
    }

    /// Reads the digits after a `.`, then an exponent and a `j`.
    fn fraction(&mut self) -> Step {
        self.kind = NumberKind::Float;
        if self.cursor.first().is_ascii_digit() {
            self.decimal_tail()?;
        }
        self.exponent_and_imaginary()
    }

    /// Reads an optional exponent, then an optional `j`.
    fn exponent_and_imaginary(&mut self) -> Step {
        if matches!(self.cursor.first(), 'e' | 'E') {
            let after = self.cursor.second();
            let signed = matches!(after, '+' | '-');
            if after.is_ascii_digit() || (signed && self.cursor.nth(2).is_ascii_digit()) {
                self.cursor.bump();
                if signed {
                    self.cursor.bump();
                }
                self.kind = NumberKind::Float;
                self.decimal_tail()?;
            } else if signed {
                self.cursor.bump();
                self.cursor.bump();
                return Err(
                    self.report_before(DiagnosticKind::InvalidLiteral(LiteralForm::Decimal))
                );
            } else {
                // The `e` starts the next token; CPython checks it as the end of the literal.
                return self.verify_end(LiteralForm::Decimal);
            }
        }
        if matches!(self.cursor.first(), 'j' | 'J') {
            self.cursor.bump();
            self.kind = NumberKind::Imaginary;
            return self.verify_end(LiteralForm::Imaginary);
        }
        self.verify_end(LiteralForm::Decimal)
    }

    /// Reads decimal digits, each `_` between two of them.
    fn decimal_tail(&mut self) -> Step {
        loop {
            self.cursor
                .eat_while(|character| character.is_ascii_digit());
            if !self.cursor.eat('_') {
                return Ok(());
            }
            if !self.cursor.first().is_ascii_digit() {
                return Err(
                    self.report_before(DiagnosticKind::InvalidLiteral(LiteralForm::Decimal))
                );
            }
        }
    }

    /// Checks what follows a literal: a keyword warns, as in `1if`; a letter or a digit fails.
    fn verify_end(&mut self, form: LiteralForm) -> Step {
        let character = self.cursor.first();
        let rest = self.cursor.rest();
        let keyword_follows = match character {
            'a' => keyword_at(rest, "and"),
            'e' => keyword_at(rest, "else"),
            'f' => keyword_at(rest, "for"),
            'o' => keyword_at(rest, "or"),
            'n' => keyword_at(rest, "not"),
            // CPython checks only the second letter of `if`, `in` and `is`.
            'i' => matches!(self.cursor.second(), 'f' | 'n' | 's'),
            _ => false,
        };
        if keyword_follows {
            self.diagnostics.push(Diagnostic::new(
                DiagnosticKind::LiteralFollowedByKeyword(form),
                self.cursor.previous_span(),
            ));
            return Ok(());
        }
        if character.is_ascii_alphanumeric() || character == '_' {
            return Err(self.report_before(DiagnosticKind::InvalidLiteral(form)));
        }
        Ok(())
    }

    /// Reports `kind` at the last character read, where CPython places the caret after it
    /// steps back from the character that ends the literal.
    fn report_before(&mut self, kind: DiagnosticKind) -> Reported {
        let span = self.cursor.previous_span();
        self.report(kind, span)
    }

    /// Reports `kind` at the character the cursor stands on.
    fn report_here(&mut self, kind: DiagnosticKind) -> Reported {
        let span = self.cursor.next_span();
        self.report(kind, span)
    }

    fn report(&mut self, kind: DiagnosticKind, span: Span) -> Reported {
        self.diagnostics.push(Diagnostic::new(kind, span));
        Reported
    }
}

/// The base of an integer literal written with a `0x`, `0o` or `0b` prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Radix {
    Hexadecimal,
    Octal,
    Binary,
}

impl Radix {
    /// Returns whether `character` is a digit in this base.
    fn has_digit(self, character: char) -> bool {
        match self {
            Self::Hexadecimal => character.is_ascii_hexdigit(),
            Self::Octal => matches!(character, '0'..='7'),
            Self::Binary => matches!(character, '0' | '1'),
        }
    }

    /// Returns the form a message names a literal in this base by.
    const fn form(self) -> LiteralForm {
        match self {
            Self::Hexadecimal => LiteralForm::Hexadecimal,
            Self::Octal => LiteralForm::Octal,
            Self::Binary => LiteralForm::Binary,
        }
    }
}

/// Returns whether `rest` starts with `keyword` and no name character follows it.
fn keyword_at(rest: &str, keyword: &str) -> bool {
    rest.strip_prefix(keyword).is_some_and(|after| {
        after
            .chars()
            .next()
            .is_none_or(|next| !(next.is_ascii_alphanumeric() || next == '_' || !next.is_ascii()))
    })
}
