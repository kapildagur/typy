//! The pieces CPython's tokenizer gives the literal text of an f-string or a t-string in
//! (LR 2.5.7).

#[cfg(test)]
mod tests;

use super::escapes::saturating_u32;
use crate::source::Span;

/// A piece of the literal text of an f-string or a t-string, as CPython's tokenizer gives it
/// in one `FSTRING_MIDDLE` or `TSTRING_MIDDLE` token. CPython decodes each piece on its own,
/// so an error in a piece is placed at its token and counts its bytes from the piece's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InterpolatedPiece {
    text: Span,
    token: Span,
}

impl InterpolatedPiece {
    /// Returns the bytes of the piece's text, whose value `decode_interpolated_text` gives:
    /// after a `{{` or a `}}`, its first brace and not its second.
    #[must_use]
    pub const fn text(self) -> Span {
        self.text
    }

    /// Returns the bytes of the piece's token, which after a `{{` or a `}}` holds the second
    /// brace too.
    #[must_use]
    pub const fn token(self) -> Span {
        self.token
    }
}

/// Returns the pieces of `text`, the literal text of an f-string or a t-string at offset
/// `start` of its source; `raw` is whether the string's prefix holds `r`.
///
/// A piece ends after the first brace of a `{{` or a `}}`, and after the `}` of a `\N{...}`
/// escape in a string that is not raw, as CPython's tokenizer ends a token there. Empty
/// text is one empty piece.
#[must_use]
pub fn interpolated_pieces(text: &str, start: u32, raw: bool) -> Vec<InterpolatedPiece> {
    let bytes = text.as_bytes();
    let at = |index: usize| start.saturating_add(saturating_u32(index));
    let piece = |from: usize, text_end: usize, token_end: usize| InterpolatedPiece {
        text: Span::new(at(from), at(text_end)),
        token: Span::new(at(from), at(token_end)),
    };
    let mut pieces = Vec::new();
    let mut piece_start = 0;
    let mut index = 0;
    let mut named_escape = false;
    while index < bytes.len() {
        let token_end = match bytes[index] {
            b'\\' => {
                // A backslash keeps the character after it from ending a piece, but for a
                // brace, which the tokenizer reads on its own.
                index += match bytes.get(index + 1) {
                    Some(b'{' | b'}') => 1,
                    Some(b'N') if !raw && bytes.get(index + 2) == Some(&b'{') => {
                        named_escape = true;
                        3
                    }
                    _ => 2,
                };
                continue;
            }
            b'}' if named_escape => index + 1,
            brace @ (b'{' | b'}') if bytes.get(index + 1) == Some(&brace) => index + 2,
            _ => {
                index += 1;
                continue;
            }
        };
        pieces.push(piece(piece_start, index + 1, token_end));
        named_escape = false;
        piece_start = token_end;
        index = token_end;
    }
    if piece_start < bytes.len() || pieces.is_empty() {
        pieces.push(piece(piece_start, bytes.len(), bytes.len()));
    }
    pieces
}
