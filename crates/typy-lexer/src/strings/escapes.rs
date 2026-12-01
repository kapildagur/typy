//! Escape sequences of string and bytes literals, decoded as CPython's `unicodeescape` and
//! `escape_decode` codecs decode them (LR 2.5.4, ADR-0024).
//!
//! CPython reads a literal's text with universal newlines, and hands its codec a view of the
//! text in which each non-ASCII character is the ten bytes of a `\U` escape, and a backslash
//! before one, or at the end, is `\`. Error messages count the bytes of that view, so
//! the decoder counts them too.

mod bytes;

#[cfg(test)]
mod tests;

pub(crate) use bytes::decode_bytes;

use super::named::character_named;
use super::text::Text;
use crate::diagnostics::{DiagnosticKind, EscapeProblem};

/// The bytes CPython's view gives a non-ASCII character: `\Uxxxxxxxx`.
const WIDE: usize = 10;
/// The extra bytes of `\` for a backslash before a non-ASCII character or the end.
const LONE_BACKSLASH: usize = 5;

/// The largest code point.
const MAX_CODE_POINT: u32 = 0x10_FFFF;

/// The first escape of a literal that CPython warns about, by its byte offsets in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Warning {
    pub(crate) kind: DiagnosticKind,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

/// What decoding a literal's text gives: its value and the escape CPython warns about, or
/// the error CPython's codec raises, after which the value is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Decoding<T> {
    pub(crate) value: T,
    pub(crate) warning: Option<Warning>,
    pub(crate) error: Option<DiagnosticKind>,
}

impl<T: Default> Decoding<T> {
    fn failed(error: DiagnosticKind) -> Self {
        Self {
            value: T::default(),
            warning: None,
            error: Some(error),
        }
    }
}

/// Returns the characters of `text` with their byte offsets, CR LF and a lone CR read as LF.
pub(crate) fn normalized(text: &str) -> Vec<(usize, char)> {
    let mut characters: Vec<(usize, char)> = Vec::with_capacity(text.len());
    let mut after_carriage_return = false;
    for (offset, character) in text.char_indices() {
        if character == '\n' && after_carriage_return {
            after_carriage_return = false;
            continue;
        }
        after_carriage_return = character == '\r';
        let character = if after_carriage_return {
            '\n'
        } else {
            character
        };
        characters.push((offset, character));
    }
    characters
}

/// Returns the value of `text` with newlines read as LF and no escape decoded.
pub(crate) fn raw_text(text: &str) -> Text {
    let mut value = Text::default();
    for (_, character) in normalized(text) {
        value.push(u32::from(character));
    }
    value
}

/// Returns the value of a simple escape's letter, such as `n`, or `None`.
fn simple(letter: char) -> Option<u32> {
    let value = match letter {
        '\\' => '\\',
        '\'' => '\'',
        '"' => '"',
        'a' => '\x07',
        'b' => '\x08',
        'f' => '\x0c',
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        'v' => '\x0b',
        _ => return None,
    };
    Some(u32::from(value))
}

/// The state of decoding the text of a `str` literal.
struct TextDecoder<'a> {
    text: &'a str,
    characters: &'a [(usize, char)],
    index: usize,
    /// The offset of the next character in CPython's view.
    position: usize,
    value: Text,
    warning: Option<Warning>,
}

/// Decodes the text of a `str` literal that is not raw.
pub(crate) fn decode_text(text: &str) -> Decoding<Text> {
    let characters = normalized(text);
    let mut decoder = TextDecoder {
        text,
        characters: &characters,
        index: 0,
        position: 0,
        value: Text::default(),
        warning: None,
    };
    while decoder.index < characters.len() {
        if let Err(error) = decoder.step() {
            return Decoding::failed(error);
        }
    }
    Decoding {
        value: decoder.value,
        warning: decoder.warning,
        error: None,
    }
}

impl TextDecoder<'_> {
    fn character(&self, index: usize) -> Option<char> {
        self.characters.get(index).map(|&(_, character)| character)
    }

    /// Returns the byte offset in the text of the character at `index`, or the text's end.
    fn offset(&self, index: usize) -> usize {
        self.characters
            .get(index)
            .map_or(self.text.len(), |&(offset, _)| offset)
    }

    /// Returns the bytes of CPython's view from the character at `index` to the end. CPython
    /// copies a backslash together with the character after it, so a pair is never split.
    fn view_length(&self, index: usize) -> usize {
        let rest = &self.characters[index.min(self.characters.len())..];
        let mut length = 0;
        let mut at = 0;
        while let Some(&(_, character)) = rest.get(at) {
            at += 1;
            if character != '\\' {
                length += if character.is_ascii() { 1 } else { WIDE };
            } else if rest.get(at).is_some_and(|&(_, next)| next.is_ascii()) {
                length += 2;
                at += 1;
            } else {
                length += 1 + LONE_BACKSLASH;
            }
        }
        length
    }

    fn error(&self, problem: EscapeProblem, end: usize) -> DiagnosticKind {
        DiagnosticKind::InvalidUnicodeEscape {
            problem,
            start: saturating_u32(self.position),
            end: saturating_u32(end),
        }
    }

    /// Decodes the character at the index, or the escape it starts.
    fn step(&mut self) -> Result<(), DiagnosticKind> {
        let (_, character) = self.characters[self.index];
        if character != '\\' {
            self.value.push(u32::from(character));
            self.position += if character.is_ascii() { 1 } else { WIDE };
            self.index += 1;
            return Ok(());
        }
        match self.character(self.index + 1) {
            None => self.lone_backslash(),
            Some(next) if !next.is_ascii() => self.lone_backslash(),
            Some('\n') => self.advance(2),
            Some(letter @ '0'..='7') => self.octal(letter),
            Some(letter @ ('x' | 'u' | 'U')) => self.hexadecimal(letter)?,
            Some('N') => self.named()?,
            Some(letter) => self.simple_or_kept(letter),
        }
        Ok(())
    }

    /// Decodes a simple escape, such as `\\n`, or keeps an unknown one as written, warning.
    fn simple_or_kept(&mut self, letter: char) {
        if let Some(value) = simple(letter) {
            self.value.push(value);
        } else {
            self.warn(DiagnosticKind::InvalidEscapeSequence(letter), 2);
            self.value.push(u32::from('\\'));
            self.value.push(u32::from(letter));
        }
        self.advance(2);
    }

    fn advance(&mut self, characters: usize) {
        self.index += characters;
        self.position += characters;
    }

    /// Keeps a backslash before a non-ASCII character, or at the end, as it is.
    fn lone_backslash(&mut self) {
        self.value.push(u32::from('\\'));
        self.index += 1;
        self.position += 1 + LONE_BACKSLASH;
    }

    /// Records the first escape CPython warns about, spanning `characters` from its backslash.
    fn warn(&mut self, kind: DiagnosticKind, characters: usize) {
        if self.warning.is_none() {
            self.warning = Some(Warning {
                kind,
                start: self.offset(self.index),
                end: self.offset(self.index + characters),
            });
        }
    }

    /// Decodes one to three octal digits; past `\377` CPython warns.
    fn octal(&mut self, first: char) {
        let mut value = first.to_digit(8).unwrap_or(0);
        let mut length = 2;
        while length < 4 {
            match self
                .character(self.index + length)
                .and_then(|digit| digit.to_digit(8))
            {
                Some(digit) => value = value * 8 + digit,
                None => break,
            }
            length += 1;
        }
        if value > 0o377 {
            let value = u16::try_from(value).unwrap_or(u16::MAX);
            self.warn(DiagnosticKind::InvalidOctalEscape(value), length);
        }
        self.value.push(value);
        self.advance(length);
    }

    /// Decodes `\xhh`, `\uhhhh` or `\Uhhhhhhhh`.
    fn hexadecimal(&mut self, letter: char) -> Result<(), DiagnosticKind> {
        let count = match letter {
            'x' => 2,
            'u' => 4,
            _ => 8,
        };
        let mut value: u32 = 0;
        for at in 2..2 + count {
            let Some(digit) = self
                .character(self.index + at)
                .and_then(|digit| digit.to_digit(16))
            else {
                return Err(self.error(EscapeProblem::Truncated(letter), self.position + at));
            };
            value = value * 16 + digit;
        }
        if value > MAX_CODE_POINT {
            let end = self.position + 2 + count;
            return Err(self.error(EscapeProblem::IllegalCharacter, end));
        }
        self.value.push(value);
        self.advance(2 + count);
        Ok(())
    }

    /// Decodes `\N{name}`, a character's name or alias in either case.
    fn named(&mut self) -> Result<(), DiagnosticKind> {
        if self.character(self.index + 2) != Some('{') {
            return Err(self.error(EscapeProblem::MalformedName, self.position + 2));
        }
        let first = self.index + 3;
        let Some(length) = self.characters[first.min(self.characters.len())..]
            .iter()
            .position(|&(_, character)| character == '}')
        else {
            let end = self.position + 3 + self.view_length(first);
            return Err(self.error(EscapeProblem::MalformedName, end));
        };
        if length == 0 {
            return Err(self.error(EscapeProblem::MalformedName, self.position + 3));
        }
        let name: String = self.characters[first..first + length]
            .iter()
            .map(|&(_, character)| character)
            .collect();
        let view = self.view_length(first) - self.view_length(first + length);
        let end = self.position + 3 + view + 1;
        let code_point = name
            .is_ascii()
            .then(|| character_named(&name))
            .flatten()
            .ok_or_else(|| self.error(EscapeProblem::UnknownName, end))?;
        self.value.push(code_point);
        self.index = first + length + 1;
        self.position = end;
        Ok(())
    }
}

/// Converts an offset to `u32`, saturating, since the text may come from outside a `Source`.
pub(crate) fn saturating_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
