//! The value of a string or bytes literal, and of the literal text of an f-string or a
//! t-string (LR 2.5, ADR-0022, ADR-0024).

#[cfg(test)]
mod tests;

use std::ops::Range;

use super::StringPrefix;
use super::escapes::{self, Decoding, normalized, saturating_u32};
use super::text::Text;
use crate::diagnostics::{Decoded, Diagnostic, DiagnosticKind};
use crate::source::Span;

/// The value of a string or bytes literal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StringValue {
    /// The value of a `str` literal.
    Text(Text),
    /// The value of a bytes literal.
    Bytes(Vec<u8>),
}

/// Returns the value of the string or bytes literal `text`, its prefix and quotes included,
/// which starts at offset `start` of its source.
///
/// An escape CPython warns about gives a warning at the escape; an escape its codec refuses,
/// or a non-ASCII character in bytes, gives an error at the literal, and an empty value.
/// Other text, which is no literal, gives some value and never a panic.
#[must_use]
pub fn decode_string(text: &str, start: u32) -> Decoded<StringValue> {
    let (prefix, body) = parts(text);
    let body_text = text.get(body.clone()).unwrap_or_default();
    let whole = Span::new(start, start.saturating_add(saturating_u32(text.len())));
    let body_start = start.saturating_add(saturating_u32(body.start));
    if prefix.is_bytes() {
        let decoding = if !body_text.is_ascii() {
            Decoding {
                value: Vec::new(),
                warning: None,
                error: Some(DiagnosticKind::NonAsciiBytes),
            }
        } else if prefix.is_raw() {
            let value = normalized(body_text)
                .iter()
                .map(|&(_, character)| u8::try_from(character).unwrap_or(0))
                .collect();
            Decoding {
                value,
                warning: None,
                error: None,
            }
        } else {
            escapes::decode_bytes(body_text)
        };
        return report(decoding, body_start, whole, StringValue::Bytes);
    }
    let decoding = if prefix.is_raw() {
        Decoding {
            value: escapes::raw_text(body_text),
            warning: None,
            error: None,
        }
    } else {
        escapes::decode_text(body_text)
    };
    report(decoding, body_start, whole, StringValue::Text)
}

/// Returns the value of `text`, the literal text of an f-string or a t-string, which starts
/// at offset `start` of its source; `raw` is whether the string's prefix holds `r`.
///
/// Each `{{` and `}}` is one brace. CPython decodes the text in pieces that end after the
/// first brace of each pair, so an error is placed at its piece and counts its bytes from
/// the piece's start. A backslash before a brace is not warned about again, since the
/// lexer warns about it.
#[must_use]
pub fn decode_interpolated_text(text: &str, start: u32, raw: bool) -> Decoded<Text> {
    let mut value = Text::default();
    let mut diagnostics = Vec::new();
    for piece in pieces(text, raw) {
        let piece_text = &text[piece.clone()];
        let piece_start = start.saturating_add(saturating_u32(piece.start));
        let decoding = if raw {
            Decoding {
                value: escapes::raw_text(piece_text),
                warning: None,
                error: None,
            }
        } else {
            escapes::decode_text(piece_text)
        };
        if let Some(error) = decoding.error {
            let end = piece_start.saturating_add(saturating_u32(piece_text.len()));
            diagnostics.push(Diagnostic::new(error, Span::new(piece_start, end)));
            return Decoded::new(Text::default(), diagnostics);
        }
        let warning = decoding.warning.filter(|warning| {
            !matches!(
                warning.kind,
                DiagnosticKind::InvalidEscapeSequence('{' | '}')
            )
        });
        diagnostics.extend(warning.map(|warning| {
            Diagnostic::new(
                warning.kind,
                Span::new(
                    piece_start.saturating_add(saturating_u32(warning.start)),
                    piece_start.saturating_add(saturating_u32(warning.end)),
                ),
            )
        }));
        for code_point in decoding.value.code_points() {
            value.push(code_point);
        }
    }
    Decoded::new(value, diagnostics)
}

/// Returns the prefix of a literal's text and the range of its body, between its quotes.
fn parts(text: &str) -> (StringPrefix, Range<usize>) {
    let (prefix, letters) = StringPrefix::before_quote(text).unwrap_or_default();
    let quote = text.as_bytes().get(letters).copied().unwrap_or(b'\'');
    let tripled = [quote; 3];
    let triple = text.as_bytes()[letters..].starts_with(&tripled) && text.len() >= letters + 6;
    let width = if triple { 3 } else { 1 };
    let body_start = (letters + width).min(text.len());
    let body_end = text.len().saturating_sub(width).max(body_start);
    (prefix, body_start..body_end)
}

/// Returns the pieces CPython decodes the literal text of an f-string in: each ends after the
/// first brace of a `{{` or `}}`, whose second brace belongs to no piece. A `\N{...}` escape,
/// in a string that is not raw, holds braces of its own.
fn pieces(text: &str, raw: bool) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut index = 0;
    while index < bytes.len() {
        let pair = bytes.get(index + 1) == Some(&bytes[index]);
        match bytes[index] {
            b'\\' if !raw && bytes[index + 1..].starts_with(b"N{") => {
                let close = bytes[index..].iter().position(|&byte| byte == b'}');
                index += close.map_or(bytes.len() - index, |close| close + 1);
            }
            b'\\' if !raw && !matches!(bytes.get(index + 1), Some(b'{' | b'}')) => index += 2,
            b'{' | b'}' if pair => {
                pieces.push(start..index + 1);
                index += 2;
                start = index;
            }
            _ => index += 1,
        }
    }
    let end = bytes.len();
    if start < end {
        pieces.push(start..end);
    }
    pieces
}

/// Places what decoding found in the source: a warning at its escape, an error at the whole
/// literal.
fn report<T, U>(
    decoding: Decoding<T>,
    body_start: u32,
    whole: Span,
    wrap: impl FnOnce(T) -> U,
) -> Decoded<U> {
    let mut diagnostics = Vec::new();
    if let Some(warning) = decoding.warning {
        let span = Span::new(
            body_start.saturating_add(saturating_u32(warning.start)),
            body_start.saturating_add(saturating_u32(warning.end)),
        );
        diagnostics.push(Diagnostic::new(warning.kind, span));
    }
    if let Some(error) = decoding.error {
        diagnostics.push(Diagnostic::new(error, whole));
    }
    Decoded::new(wrap(decoding.value), diagnostics)
}
