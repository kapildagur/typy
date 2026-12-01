//! Escape sequences of bytes literals, decoded as CPython's `escape_decode` codec decodes
//! them (LR 2.5.4).

use super::{Decoding, Warning, normalized, saturating_u32, simple};
use crate::diagnostics::DiagnosticKind;

/// Decodes the text of a bytes literal that is not raw; it holds only ASCII characters.
pub(crate) fn decode_bytes(text: &str) -> Decoding<Vec<u8>> {
    let characters = normalized(text);
    let byte = |index: usize| characters.get(index).map(|&(_, character)| character);
    let offset = |index: usize| {
        characters
            .get(index)
            .map_or(text.len(), |&(offset, _)| offset)
    };
    let mut value = Vec::with_capacity(text.len());
    let mut warning = None;
    let mut warn = |kind, index: usize, length: usize| {
        if warning.is_none() {
            warning = Some(Warning {
                kind,
                start: offset(index),
                end: offset(index + length),
            });
        }
    };
    let mut index = 0;
    while let Some(character) = byte(index) {
        index += 1;
        if character != '\\' {
            value.push(low_byte(u32::from(character)));
            continue;
        }
        let Some(letter) = byte(index) else {
            value.push(b'\\');
            break;
        };
        index += 1;
        if letter == '\n' {
            continue;
        }
        if let Some(simple) = simple(letter) {
            value.push(low_byte(simple));
            continue;
        }
        if let Some(first) = letter.to_digit(8) {
            let mut code = first;
            let mut length = 2;
            while let Some(digit) = byte(index)
                .and_then(|digit| digit.to_digit(8))
                .filter(|_| length < 4)
            {
                code = code * 8 + digit;
                index += 1;
                length += 1;
            }
            if code > 0o377 {
                let code = u16::try_from(code).unwrap_or(u16::MAX);
                warn(
                    DiagnosticKind::InvalidOctalEscape(code),
                    index - length,
                    length,
                );
            }
            value.push(low_byte(code));
            continue;
        }
        if letter == 'x' {
            let digits = byte(index)
                .and_then(|high| high.to_digit(16))
                .zip(byte(index + 1).and_then(|low| low.to_digit(16)));
            let Some((high, low)) = digits else {
                let position = saturating_u32(index - 2);
                return Decoding::failed(DiagnosticKind::InvalidBytesHexEscape { position });
            };
            value.push(low_byte(high * 16 + low));
            index += 2;
            continue;
        }
        warn(DiagnosticKind::InvalidEscapeSequence(letter), index - 2, 2);
        value.extend([b'\\', low_byte(u32::from(letter))]);
    }
    Decoding {
        value,
        warning,
        error: None,
    }
}

/// Returns the low eight bits of `value`, as CPython stores an octal escape past `\377`.
fn low_byte(value: u32) -> u8 {
    u8::try_from(value & 0xFF).unwrap_or(0)
}
