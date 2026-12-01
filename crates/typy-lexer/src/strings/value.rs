//! The value of a string or bytes literal, and of the literal text of an f-string or a
//! t-string (LR 2.5, ADR-0022, ADR-0024).

#[cfg(test)]
mod tests;

use std::ops::Range;

use super::StringPrefix;
use super::escapes::{self, Decoding, normalized, saturating_u32};
use super::pieces::interpolated_pieces;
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
/// Each `{{` and `}}` is one brace. CPython decodes the text in the pieces
/// `interpolated_pieces` gives, so an error is placed at its piece's token and counts its
/// bytes from the piece's start. A backslash before a brace is not warned about again,
/// since the lexer warns about it.
#[must_use]
pub fn decode_interpolated_text(text: &str, start: u32, raw: bool) -> Decoded<Text> {
    let mut value = Text::default();
    let mut diagnostics = Vec::new();
    for piece in interpolated_pieces(text, start, raw) {
        let piece_start = piece.text().start();
        let piece_text =
            &text[(piece_start - start) as usize..(piece.text().end() - start) as usize];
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
            diagnostics.push(Diagnostic::new(error, piece.token()));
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
