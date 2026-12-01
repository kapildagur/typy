//! Source text the lexer reads, the spans of tokens in it, and line positions (LR 2.1).

mod cursor;
mod line_index;
mod span;

#[cfg(test)]
mod tests;

use std::fmt;

pub(crate) use cursor::Cursor;
pub use line_index::{LineIndex, Position};
pub use span::Span;

/// The largest source the lexer accepts, in bytes: 16 MiB, which bounds memory and fits `u32`.
pub const MAX_SOURCE_LENGTH: usize = 16 * 1024 * 1024;

/// The byte-order mark an editor may write at the start of a UTF-8 file.
const BYTE_ORDER_MARK: char = '\u{feff}';

/// Python source text, checked to be within the size limit and free of NUL characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source<'text> {
    text: &'text str,
    start: u32,
}

impl<'text> Source<'text> {
    /// Returns the source of `text`, or the reason the lexer cannot read it.
    pub fn new(text: &'text str) -> Result<Self, SourceError> {
        if text.len() > MAX_SOURCE_LENGTH {
            return Err(SourceError::TooLarge { length: text.len() });
        }
        if let Some(offset) = text.bytes().position(|byte| byte == 0) {
            return Err(SourceError::NullCharacter {
                offset: to_offset(offset),
            });
        }
        let start = if text.starts_with(BYTE_ORDER_MARK) {
            BYTE_ORDER_MARK.len_utf8()
        } else {
            0
        };
        Ok(Self {
            text,
            start: to_offset(start),
        })
    }

    /// Returns the whole text, a byte-order mark included.
    #[must_use]
    pub fn text(&self) -> &'text str {
        self.text
    }

    /// Returns the offset where lexing starts: 3 after a byte-order mark, otherwise 0.
    #[must_use]
    pub fn start(&self) -> u32 {
        self.start
    }

    /// Returns the text a span covers.
    ///
    /// # Panics
    ///
    /// Panics when the span is not inside this source or does not fall on character boundaries.
    #[must_use]
    pub fn slice(&self, span: Span) -> &'text str {
        &self.text[span.start() as usize..span.end() as usize]
    }
}

/// The reason a text cannot be lexed at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SourceError {
    /// The text is longer than [`MAX_SOURCE_LENGTH`].
    TooLarge {
        /// The length of the text in bytes.
        length: usize,
    },
    /// The text holds a NUL character, which CPython refuses anywhere in source.
    NullCharacter {
        /// The byte offset of the first NUL.
        offset: u32,
    },
}

impl fmt::Display for SourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { length } => write!(
                formatter,
                "source is {length} bytes, more than the limit of {MAX_SOURCE_LENGTH} bytes"
            ),
            Self::NullCharacter { .. } => {
                formatter.write_str("source code cannot contain null bytes")
            }
        }
    }
}

impl std::error::Error for SourceError {}

/// Converts a byte offset within [`MAX_SOURCE_LENGTH`] to the `u32` that spans hold.
pub(crate) fn to_offset(offset: usize) -> u32 {
    u32::try_from(offset).expect("a source within MAX_SOURCE_LENGTH has u32 offsets")
}
