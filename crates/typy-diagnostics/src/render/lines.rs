//! The lines of a source, and the columns of a place on its line: counted in code points
//! for the location, and in columns of the terminal, a tab taking four, for underlines.

/// How many columns a tab takes when a line is shown.
const TAB_WIDTH: usize = 4;

/// The lines of a source text: where each starts, after a line feed, a carriage return
/// and a line feed, or a lone carriage return.
pub(super) struct Lines<'text> {
    text: &'text str,
    starts: Vec<usize>,
}

impl<'text> Lines<'text> {
    pub(super) fn new(text: &'text str) -> Self {
        let bytes = text.as_bytes();
        let mut starts = vec![0];
        for (index, &byte) in bytes.iter().enumerate() {
            let ends_line =
                byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n'));
            if ends_line {
                starts.push(index + 1);
            }
        }
        Self { text, starts }
    }

    /// Returns `offset` moved inside the text and back to the start of its character, so
    /// a span a phase got wrong is shown rather than refused.
    pub(super) fn clamp(&self, offset: u32) -> usize {
        let mut offset = (offset as usize).min(self.text.len());
        while !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }

    /// Returns the index, from 0, of the line that holds `offset`.
    pub(super) fn line_of(&self, offset: usize) -> usize {
        self.starts.partition_point(|&start| start <= offset) - 1
    }

    /// Returns where line `line` starts.
    pub(super) fn start(&self, line: usize) -> usize {
        self.starts[line]
    }

    /// Returns the text of line `line`, without its line ending.
    pub(super) fn text(&self, line: usize) -> &'text str {
        let start = self.starts[line];
        let end = self
            .starts
            .get(line + 1)
            .copied()
            .unwrap_or(self.text.len());
        self.text[start..end].trim_end_matches(['\n', '\r'])
    }
}

/// Returns how many columns `text` takes when shown: a tab four, any other character
/// one.
pub(super) fn width(text: &str) -> usize {
    text.chars()
        .map(|character| if character == '\t' { TAB_WIDTH } else { 1 })
        .sum()
}

/// Returns `text` as it is shown, each tab written as four spaces.
pub(super) fn expand(text: &str) -> String {
    text.replace('\t', &" ".repeat(TAB_WIDTH))
}
