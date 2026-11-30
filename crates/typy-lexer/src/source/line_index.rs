//! Line and column of a byte offset, for reporting positions as CPython does.

use super::to_offset;

/// A line and a column in the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position {
    /// The line number, from 1.
    pub line: u32,
    /// The column in characters (code points), from 0, as CPython's `tokenize` counts.
    pub column: u32,
}

/// The offsets where each physical line starts, after LF, CR LF or a lone CR (LR 2.1.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIndex {
    line_starts: Vec<u32>,
}

impl LineIndex {
    /// Returns the index of the lines of `text`.
    #[must_use]
    pub fn new(text: &str) -> Self {
        let bytes = text.as_bytes();
        let mut line_starts = vec![0];
        for (index, &byte) in bytes.iter().enumerate() {
            let ends_line =
                byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n'));
            if ends_line {
                line_starts.push(to_offset(index + 1));
            }
        }
        Self { line_starts }
    }

    /// Returns the number of lines; text that ends with a newline has an empty last line.
    #[must_use]
    pub fn line_count(&self) -> u32 {
        to_offset(self.line_starts.len())
    }

    /// Returns the line and column of `offset` in `text`, the text this index was made from.
    ///
    /// # Panics
    ///
    /// Panics when `offset` is past the end of `text` or inside a character.
    #[must_use]
    pub fn position(&self, text: &str, offset: u32) -> Position {
        let line_index = self.line_starts.partition_point(|&start| start <= offset) - 1;
        let line_start = self.line_starts[line_index] as usize;
        let column = text[line_start..offset as usize].chars().count();
        Position {
            line: to_offset(line_index + 1),
            column: to_offset(column),
        }
    }
}
