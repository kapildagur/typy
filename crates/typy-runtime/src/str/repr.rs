//! `repr()` of a `str`, as CPython's `unicode_repr` writes it: the text between single
//! quotes, or double quotes when it holds a single quote and no double one; a backslash
//! before each backslash and each quote like those around it; `\t`, `\n` and `\r`; and
//! `\xhh`, `\uhhhh` or `\Uhhhhhhhh` for each other code point that is not printable.

#[cfg(test)]
mod tests;

use super::Str;
use super::convert::{decode, hexadecimal};
use crate::unicode::printable;

/// What `repr()` writes for one code point.
#[derive(Debug, Clone, Copy)]
enum Piece<'text> {
    /// The code point's own bytes.
    Itself(&'text [u8]),
    /// A backslash, then the ASCII byte that names the code point, as `\\` or `\n`.
    Escaped(u8),
    /// A backslash, the letter `x`, `u` or `U`, then the code point in two, four or eight
    /// hexadecimal digits.
    Hexadecimal(u8, u32),
}

impl Piece<'_> {
    /// Returns the piece of `code_point`, whose bytes are `own`, in a text between the
    /// quotes `quote`.
    fn of(code_point: u32, own: &[u8], quote: u8) -> Piece<'_> {
        match code_point {
            0x5C => Piece::Escaped(b'\\'),
            0x09 => Piece::Escaped(b't'),
            0x0A => Piece::Escaped(b'n'),
            0x0D => Piece::Escaped(b'r'),
            _ if code_point == u32::from(quote) => Piece::Escaped(quote),
            _ if printable(code_point) => Piece::Itself(own),
            0..=0xFF => Piece::Hexadecimal(b'x', code_point),
            0x100..=0xFFFF => Piece::Hexadecimal(b'u', code_point),
            _ => Piece::Hexadecimal(b'U', code_point),
        }
    }

    /// Returns the number of bytes and of code points the piece writes, which are the same
    /// for an escape, as it is ASCII.
    fn size(self) -> (usize, usize) {
        match self {
            Self::Itself(own) => (own.len(), 1),
            Self::Escaped(_) => (2, 2),
            Self::Hexadecimal(letter, _) => {
                let length = 2 + digits(letter);
                (length, length)
            }
        }
    }

    /// Writes the piece at the start of `into` and returns the number of bytes written.
    fn write(self, into: &mut [u8]) -> usize {
        match self {
            Self::Itself(own) => into[..own.len()].copy_from_slice(own),
            Self::Escaped(byte) => into[..2].copy_from_slice(&[b'\\', byte]),
            Self::Hexadecimal(letter, code_point) => {
                into[..2].copy_from_slice(&[b'\\', letter]);
                hexadecimal(code_point, &mut into[2..2 + digits(letter)]);
            }
        }
        self.size().0
    }
}

/// Returns the number of hexadecimal digits after the letter of an escape.
const fn digits(letter: u8) -> usize {
    match letter {
        b'x' => 2,
        b'u' => 4,
        _ => 8,
    }
}

/// Returns each code point of `bytes`, generalized UTF-8, with its own bytes.
fn code_points(bytes: &[u8]) -> impl Iterator<Item = (u32, &[u8])> {
    let mut rest = bytes;
    core::iter::from_fn(move || {
        let &lead = rest.first()?;
        let length = match lead {
            0..=0x7F => 1,
            0x80..=0xDF => 2,
            0xE0..=0xEF => 3,
            _ => 4,
        };
        let (own, after) = rest.split_at(length);
        rest = after;
        Some((decode(own), own))
    })
}

/// Returns `repr(text)`, a new reference, which holds no lone surrogate, as it escapes
/// each. A text holds fewer than 2^48 bytes on the machines TyPy targets, so four times
/// it, the most an escape makes of it, fits a word.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn typy_str_repr(text: Str) -> Str {
    let bytes = text.bytes();
    // A quote is one ASCII byte, which the UTF-8 of no other code point holds.
    let quote = if bytes.contains(&b'\'') && !bytes.contains(&b'"') {
        b'"'
    } else {
        b'\''
    };
    let (mut length, mut characters, mut ascii) = (2, 2, true);
    for (code_point, own) in code_points(bytes) {
        let piece = Piece::of(code_point, own, quote);
        let (piece_bytes, piece_characters) = piece.size();
        length += piece_bytes;
        characters += piece_characters;
        ascii &= !matches!(piece, Piece::Itself(own) if own.len() > 1);
    }
    Str::filled(length, characters, ascii, |into| {
        into[0] = quote;
        let mut at = 1;
        for (code_point, own) in code_points(bytes) {
            at += Piece::of(code_point, own, quote).write(&mut into[at..]);
        }
        into[at] = quote;
    })
}
