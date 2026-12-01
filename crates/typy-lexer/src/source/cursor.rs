//! A cursor over the characters of a source, with the newline CPython adds at the end.

use super::{Source, Span, to_offset};

/// The character the cursor gives past the end of the input; a source holds no NUL.
const END_OF_INPUT: char = '\0';

/// Reads a source one character at a time and counts its lines; text without a final newline
/// gets an implicit one of zero width, as CPython adds one.
#[derive(Debug, Clone)]
pub(crate) struct Cursor<'text> {
    text: &'text str,
    position: u32,
    line: u32,
    implicit_newline: bool,
}

impl<'text> Cursor<'text> {
    pub(crate) fn new(source: &Source<'text>) -> Self {
        let text = source.text();
        let body = &text[source.start() as usize..];
        let implicit_newline = !body.is_empty() && !body.ends_with(['\n', '\r']);
        Self {
            text,
            position: source.start(),
            line: 1,
            implicit_newline,
        }
    }

    /// Returns the byte offset of the next character.
    pub(crate) fn position(&self) -> u32 {
        self.position
    }

    /// Returns the number of the physical line the next character is on, from 1.
    pub(crate) fn line(&self) -> u32 {
        self.line
    }

    /// Returns the text not read yet, without the implicit newline.
    pub(crate) fn rest(&self) -> &'text str {
        &self.text[self.position as usize..]
    }

    /// Returns the text from `start` up to the cursor.
    pub(crate) fn text_from(&self, start: u32) -> &'text str {
        &self.text[start as usize..self.position as usize]
    }

    /// Returns the span from `start` up to the cursor.
    pub(crate) fn span_from(&self, start: u32) -> Span {
        Span::new(start, self.position)
    }

    /// Returns the span of the character before the cursor, where CPython places the caret of
    /// most errors; it is empty at the start of the text.
    pub(crate) fn previous_span(&self) -> Span {
        let before = &self.text[..self.position as usize];
        let start = before
            .char_indices()
            .next_back()
            .map_or(self.position, |(index, _)| to_offset(index));
        Span::new(start, self.position)
    }

    /// Returns the span of the character after the cursor; it is empty at the end of the text.
    pub(crate) fn next_span(&self) -> Span {
        let width = self.rest().chars().next().map_or(0, char::len_utf8);
        Span::new(self.position, self.position + to_offset(width))
    }

    /// Returns the offset where the physical line of the cursor ends: its newline, or the end
    /// of the text where the newline is the implicit one.
    pub(crate) fn end_of_line(&self) -> u32 {
        let rest = &self.text.as_bytes()[self.position as usize..];
        let length = rest
            .iter()
            .position(|&byte| byte == b'\n' || byte == b'\r')
            .unwrap_or(rest.len());
        self.position + to_offset(length)
    }

    /// Returns the next character, `\n` for the implicit newline, or [`END_OF_INPUT`].
    pub(crate) fn first(&self) -> char {
        // Most source is ASCII, so the next byte is read without decoding.
        match self.text.as_bytes().get(self.position as usize) {
            Some(&byte) if byte.is_ascii() => char::from(byte),
            Some(_) => self.rest().chars().next().unwrap_or(END_OF_INPUT),
            None if self.implicit_newline => '\n',
            None => END_OF_INPUT,
        }
    }

    /// Returns the character after the next one.
    pub(crate) fn second(&self) -> char {
        self.nth(1)
    }

    /// Returns the character `count` places ahead.
    pub(crate) fn nth(&self, count: usize) -> char {
        self.rest()
            .chars()
            .chain(self.implicit_newline.then_some('\n'))
            .nth(count)
            .unwrap_or(END_OF_INPUT)
    }

    /// Returns whether every character, the implicit newline included, has been read.
    pub(crate) fn is_at_end(&self) -> bool {
        self.position as usize == self.text.len() && !self.implicit_newline
    }

    /// Reads the next character and returns it, counting a line at each newline.
    pub(crate) fn bump(&mut self) -> char {
        let character = self.first();
        if self.position as usize == self.text.len() {
            if self.implicit_newline {
                self.implicit_newline = false;
                self.line += 1;
            }
            return character;
        }
        self.position += to_offset(character.len_utf8());
        // CR LF is one newline, counted at its LF.
        if character == '\n' || (character == '\r' && self.first() != '\n') {
            self.line += 1;
        }
        character
    }

    /// Reads the next character when it is `expected`.
    pub(crate) fn eat(&mut self, expected: char) -> bool {
        let matches = self.first() == expected;
        if matches {
            self.bump();
        }
        matches
    }

    /// Reads ASCII bytes while `predicate` holds, without decoding them.
    ///
    /// The predicate must refuse `\n` and `\r`, since the line count does not see the bytes.
    pub(crate) fn eat_ascii_while(&mut self, predicate: impl Fn(u8) -> bool) {
        let bytes = &self.text.as_bytes()[self.position as usize..];
        let count = bytes
            .iter()
            .take_while(|&&byte| byte.is_ascii() && predicate(byte))
            .count();
        self.position += to_offset(count);
    }

    /// Reads up to the next newline or the end of the input, whichever comes first.
    pub(crate) fn eat_line(&mut self) {
        self.position = self.end_of_line();
    }

    /// Reads characters while `predicate` holds, and stops at the end even if it accepts
    /// [`END_OF_INPUT`], which reading cannot pass.
    pub(crate) fn eat_while(&mut self, predicate: impl Fn(char) -> bool) {
        while self.first() != END_OF_INPUT && predicate(self.first()) {
            self.bump();
        }
    }

    /// Returns whether the next character starts a newline: LF, CR LF, CR or the implicit one.
    pub(crate) fn at_newline(&self) -> bool {
        matches!(self.first(), '\n' | '\r')
    }

    /// Reads one newline, CR LF counting as one, and returns whether there was one.
    pub(crate) fn eat_newline(&mut self) -> bool {
        match self.first() {
            '\r' => {
                self.bump();
                self.eat('\n');
                true
            }
            '\n' => {
                self.bump();
                true
            }
            _ => false,
        }
    }
}
