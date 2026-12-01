//! String and bytes literals: prefixes, quotes, and where a literal ends (LR 2.5).

mod character_names;
mod escapes;
mod named;
mod pieces;
mod text;
mod value;

#[cfg(test)]
mod tests;

pub use pieces::{InterpolatedPiece, interpolated_pieces};
pub use text::Text;
pub use value::{StringValue, decode_interpolated_text, decode_string};

use crate::diagnostics::DiagnosticKind;
use crate::source::Cursor;

/// The letters before a string's opening quote, each of `b`, `r`, `u`, `f` and `t` at most once.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct StringPrefix(u8);

impl StringPrefix {
    const BYTES: u8 = 1;
    const RAW: u8 = 1 << 1;
    const UNICODE: u8 = 1 << 2;
    const FORMATTED: u8 = 1 << 3;
    const TEMPLATE: u8 = 1 << 4;

    /// Returns whether the prefix holds `r` or `R`: backslashes are kept as they are.
    #[must_use]
    pub const fn is_raw(self) -> bool {
        self.0 & Self::RAW != 0
    }

    /// Returns whether the prefix holds `b` or `B`: the literal is `bytes`.
    #[must_use]
    pub const fn is_bytes(self) -> bool {
        self.0 & Self::BYTES != 0
    }

    /// Returns whether the prefix holds `u` or `U`, which has no effect.
    #[must_use]
    pub const fn is_unicode(self) -> bool {
        self.0 & Self::UNICODE != 0
    }

    /// Returns whether the prefix holds `f` or `F`: the literal is an f-string.
    #[must_use]
    pub const fn is_formatted(self) -> bool {
        self.0 & Self::FORMATTED != 0
    }

    /// Returns whether the prefix holds `t` or `T`: the literal is a t-string.
    #[must_use]
    pub const fn is_template(self) -> bool {
        self.0 & Self::TEMPLATE != 0
    }

    /// Returns the first pair of letters that cannot be combined, in CPython's order.
    #[must_use]
    pub const fn incompatible_letters(self) -> Option<(char, char)> {
        let pairs = [
            (Self::UNICODE, Self::BYTES, 'u', 'b'),
            (Self::UNICODE, Self::RAW, 'u', 'r'),
            (Self::UNICODE, Self::FORMATTED, 'u', 'f'),
            (Self::UNICODE, Self::TEMPLATE, 'u', 't'),
            (Self::BYTES, Self::FORMATTED, 'b', 'f'),
            (Self::BYTES, Self::TEMPLATE, 'b', 't'),
            (Self::FORMATTED, Self::TEMPLATE, 'f', 't'),
        ];
        let mut index = 0;
        while index < pairs.len() {
            let (first, second, first_letter, second_letter) = pairs[index];
            if self.0 & first != 0 && self.0 & second != 0 {
                return Some((first_letter, second_letter));
            }
            index += 1;
        }
        None
    }

    /// Returns the prefix `text` starts with and its length, when an opening quote follows it.
    ///
    /// A repeated letter, as in `bb"x"`, makes the letters a name instead, as in CPython.
    pub(crate) fn before_quote(text: &str) -> Option<(Self, usize)> {
        let mut prefix = 0;
        for (length, byte) in text.bytes().enumerate() {
            let letter = match byte.to_ascii_lowercase() {
                b'b' => Self::BYTES,
                b'r' => Self::RAW,
                b'u' => Self::UNICODE,
                b'f' => Self::FORMATTED,
                b't' => Self::TEMPLATE,
                b'\'' | b'"' if length > 0 => return Some((Self(prefix), length)),
                _ => return None,
            };
            if prefix & letter != 0 {
                return None;
            }
            prefix |= letter;
        }
        None
    }
}

impl std::fmt::Debug for StringPrefix {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let letters = [
            (self.is_bytes(), 'b'),
            (self.is_raw(), 'r'),
            (self.is_unicode(), 'u'),
            (self.is_formatted(), 'f'),
            (self.is_template(), 't'),
        ];
        let text: String = letters
            .iter()
            .filter(|(present, _)| *present)
            .map(|&(_, letter)| letter)
            .collect();
        write!(formatter, "StringPrefix({text:?})")
    }
}

/// The quotes that open and close a string literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quotes {
    /// `'`
    Single,
    /// `"`
    Double,
    /// `'''`
    TripleSingle,
    /// `"""`
    TripleDouble,
}

impl Quotes {
    /// Returns the quote character.
    #[must_use]
    pub const fn character(self) -> char {
        match self {
            Self::Single | Self::TripleSingle => '\'',
            Self::Double | Self::TripleDouble => '"',
        }
    }

    /// Returns whether the quotes are triple, which lets the literal span lines.
    #[must_use]
    pub const fn is_triple(self) -> bool {
        matches!(self, Self::TripleSingle | Self::TripleDouble)
    }

    /// Returns the quotes as they are written.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Single => "'",
            Self::Double => "\"",
            Self::TripleSingle => "'''",
            Self::TripleDouble => "\"\"\"",
        }
    }

    /// Reads the opening quotes at the cursor, which stands on a quote character.
    ///
    /// Two quotes not followed by a third are an empty string's quotes, so only one is read.
    pub(crate) fn scan_opening(cursor: &mut Cursor<'_>) -> Self {
        let character = cursor.bump();
        let triple = cursor.first() == character && cursor.second() == character;
        if triple {
            cursor.bump();
            cursor.bump();
        }
        match (character, triple) {
            ('\'', false) => Self::Single,
            ('\'', true) => Self::TripleSingle,
            (_, false) => Self::Double,
            (_, true) => Self::TripleDouble,
        }
    }
}

/// How reading a string literal ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StringEnd {
    /// The closing quotes were read.
    Closed,
    /// A newline or the end of the input came first; the diagnostic says which.
    Unterminated(DiagnosticKind),
}

/// Reads the rest of a literal after its opening `quotes`; an unterminated one ends before
/// its newline or at the end of the input.
pub(crate) fn scan_body(cursor: &mut Cursor<'_>, quotes: Quotes) -> StringEnd {
    let quote = quotes.character();
    let mut escaped_quote = false;
    loop {
        if cursor.is_at_end() {
            // The final newline has been read, so the input ended on the line before.
            let detected_at_line = cursor.line() - 1;
            let kind = if quotes.is_triple() {
                DiagnosticKind::UnterminatedTripleQuotedString { detected_at_line }
            } else {
                DiagnosticKind::UnterminatedString {
                    detected_at_line,
                    escaped_quote,
                }
            };
            return StringEnd::Unterminated(kind);
        }
        if !quotes.is_triple() && cursor.at_newline() {
            let detected_at_line = cursor.line();
            return StringEnd::Unterminated(DiagnosticKind::UnterminatedString {
                detected_at_line,
                escaped_quote,
            });
        }
        if cursor.rest().starts_with(quotes.text()) {
            for _ in 0..quotes.text().len() {
                cursor.bump();
            }
            return StringEnd::Closed;
        }
        if cursor.bump() == '\\' {
            escaped_quote |= cursor.first() == quote;
            if !cursor.eat_newline() {
                cursor.bump();
            }
        }
    }
}
