//! The value of a `str`: code points, surrogates included, in generalized UTF-8 (ADR-0022).

#[cfg(test)]
mod tests;

use std::fmt;

use crate::names::is_printable;

/// The code points of a Python `str`, held as generalized UTF-8: each code point as UTF-8
/// writes it, and a surrogate, U+D800 to U+DFFF, as three bytes of its own, never joined
/// with a neighbour, so `"\ud83d\ude00"` stays two code points, as in CPython.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct Text(Vec<u8>);

impl Text {
    /// Returns the text as a `&str`, or `None` when it holds a surrogate.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.0).ok()
    }

    /// Returns the bytes of the text in generalized UTF-8.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Returns the code points of the text, surrogates included.
    pub fn code_points(&self) -> impl Iterator<Item = u32> + '_ {
        let mut bytes = self.0.as_slice();
        std::iter::from_fn(move || {
            let (&lead, rest) = bytes.split_first()?;
            let (length, bits) = match lead {
                0x00..=0x7F => (0, u32::from(lead)),
                0xC0..=0xDF => (1, u32::from(lead & 0x1F)),
                0xE0..=0xEF => (2, u32::from(lead & 0x0F)),
                _ => (3, u32::from(lead & 0x07)),
            };
            let (continuation, after) = rest.split_at(length);
            bytes = after;
            Some(continuation.iter().fold(bits, |code_point, &byte| {
                (code_point << 6) | u32::from(byte & 0x3F)
            }))
        })
    }

    /// Returns the text as Python's `repr` writes a `str`: in single quotes, or in double
    /// quotes when it holds a single quote and no double quote; a backslash and the quote
    /// escaped, a tab, a newline and a carriage return as `\t`, `\n` and `\r`, and any
    /// other code point that `str.isprintable` refuses, a surrogate among them, as `\xhh`,
    /// `\uhhhh` or `\Uhhhhhhhh` by its size.
    #[must_use]
    pub fn repr(&self) -> String {
        let quote = if self.0.contains(&b'\'') && !self.0.contains(&b'"') {
            '"'
        } else {
            '\''
        };
        let mut out = String::with_capacity(self.0.len() + 2);
        out.push(quote);
        for code_point in self.code_points() {
            match char::from_u32(code_point) {
                Some(character) if character == quote || character == '\\' => {
                    out.push('\\');
                    out.push(character);
                }
                Some('\t') => out.push_str("\\t"),
                Some('\n') => out.push_str("\\n"),
                Some('\r') => out.push_str("\\r"),
                Some(character) if is_printable(character) => out.push(character),
                _ => {
                    let escaped = match code_point {
                        0..=0xFF => format!("\\x{code_point:02x}"),
                        0x100..=0xFFFF => format!("\\u{code_point:04x}"),
                        _ => format!("\\U{code_point:08x}"),
                    };
                    out.push_str(&escaped);
                }
            }
        }
        out.push(quote);
        out
    }

    /// Returns the number of code points, as `len()` of the `str` counts them.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.iter().filter(|&&byte| byte & 0xC0 != 0x80).count()
    }

    /// Returns whether the text is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Appends `other`, as Python joins two `str`: a surrogate at the end of one and a
    /// surrogate at the start of the other stay two code points.
    pub fn append(&mut self, other: &Self) {
        self.0.extend_from_slice(&other.0);
    }

    /// Appends a code point, which is at most U+10FFFF.
    pub(crate) fn push(&mut self, code_point: u32) {
        let continuation = |shift: u32| 0x80 | low_bits(code_point >> shift, 6);
        match code_point {
            0..=0x7F => self.0.push(low_bits(code_point, 7)),
            0x80..=0x7FF => self
                .0
                .extend([0xC0 | low_bits(code_point >> 6, 5), continuation(0)]),
            0x800..=0xFFFF => self.0.extend([
                0xE0 | low_bits(code_point >> 12, 4),
                continuation(6),
                continuation(0),
            ]),
            _ => self.0.extend([
                0xF0 | low_bits(code_point >> 18, 3),
                continuation(12),
                continuation(6),
                continuation(0),
            ]),
        }
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self(text.as_bytes().to_vec())
    }
}

impl fmt::Debug for Text {
    /// Writes the text as a quoted string, a surrogate as `\u{d800}`.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown: String = self
            .code_points()
            .map(|code_point| match char::from_u32(code_point) {
                Some(character) => character.escape_debug().to_string(),
                None => format!("\\u{{{code_point:x}}}"),
            })
            .collect();
        write!(formatter, "Text(\"{shown}\")")
    }
}

/// Returns the low `count` bits of `value` as a byte.
fn low_bits(value: u32, count: u32) -> u8 {
    u8::try_from(value & ((1 << count) - 1)).unwrap_or(0)
}
