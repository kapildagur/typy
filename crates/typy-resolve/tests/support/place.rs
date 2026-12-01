//! The place of an error after parsing as CPython gives it: the line and the offset of its
//! start and its end, offsets counted in bytes from 1 on their line.

use typy_lexer::{LineIndex, Span};

/// Returns the line, offset, end line and end offset of `span` in `text`.
pub(crate) fn place(text: &str, span: Span) -> [i64; 4] {
    let lines = LineIndex::new(text);
    let at = |offset: u32| {
        let line = lines.position(text, offset).line;
        let line_start = text[..offset as usize]
            .rfind(['\n', '\r'])
            .map_or(0, |index| index + 1);
        let column = i64::try_from(offset as usize - line_start + 1).expect("a column");
        [i64::from(line), column]
    };
    let [line, offset] = at(span.start());
    let [end_line, end_offset] = at(span.end());
    [line, offset, end_line, end_offset]
}
