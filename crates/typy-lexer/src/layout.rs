//! Line structure: indentation, brackets and line joining (LR 2.1).

#[cfg(test)]
mod tests;

use std::cmp::Ordering;

use crate::diagnostics::DiagnosticKind;
use crate::source::{Cursor, Span};

/// The columns a tab advances to a multiple of.
const TAB_SIZE: u32 = 8;

/// The most indentation levels above the first, as CPython limits them.
const MAX_INDENTATION_LEVELS: usize = 99;

/// The most brackets open at once, as CPython limits them.
const MAX_OPEN_BRACKETS: usize = 200;

/// A line's indentation, a tab counted to the next multiple of 8 and, to detect a `TabError`,
/// as one column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Indentation {
    column: u32,
    alternate_column: u32,
}

/// The indentation at the start of a logical line, and a problem met while measuring it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MeasuredIndentation {
    pub(crate) indentation: Indentation,
    pub(crate) problem: Option<(DiagnosticKind, Span)>,
}

/// Reads the whitespace and backslash joins that start a line; the whitespace before the
/// first backslash decides the indentation (LR 2.1.8).
pub(crate) fn measure(cursor: &mut Cursor<'_>) -> MeasuredIndentation {
    let mut indentation = Indentation::default();
    let mut joined_at: Option<u32> = None;
    let mut problem = None;
    loop {
        match cursor.first() {
            ' ' => {
                indentation.column += 1;
                indentation.alternate_column += 1;
            }
            '\t' => {
                indentation.column = (indentation.column / TAB_SIZE + 1) * TAB_SIZE;
                indentation.alternate_column += 1;
            }
            '\x0c' => indentation = Indentation::default(),
            '\\' => {
                if !matches!(cursor.second(), '\n' | '\r') {
                    break;
                }
                // CPython keeps 0 as "no backslash yet", so a backslash in column 0 decides nothing.
                if joined_at.is_none_or(|column| column == 0) {
                    joined_at = Some(indentation.column);
                }
                match join_lines(cursor) {
                    Ok(()) => continue,
                    Err(found) => {
                        problem = Some(found);
                        break;
                    }
                }
            }
            _ => break,
        }
        cursor.bump();
    }
    if let Some(column) = joined_at.filter(|&column| column != 0) {
        indentation = Indentation {
            column,
            alternate_column: column,
        };
    }
    MeasuredIndentation {
        indentation,
        problem,
    }
}

/// Reads a backslash and the newline it joins the next line with (LR 2.1.5).
pub(crate) fn join_lines(cursor: &mut Cursor<'_>) -> Result<(), (DiagnosticKind, Span)> {
    let backslash = cursor.position();
    cursor.bump();
    if !cursor.eat_newline() {
        let span = Span::new(backslash, backslash + 1);
        return Err((
            DiagnosticKind::UnexpectedCharacterAfterLineContinuation,
            span,
        ));
    }
    if cursor.is_at_end() {
        return Err((
            DiagnosticKind::UnexpectedEndOfFile,
            Span::new(backslash, backslash + 1),
        ));
    }
    Ok(())
}

/// The indentation of each open block, the outermost at 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IndentationStack {
    levels: Vec<Indentation>,
}

/// What a logical line's indentation does to the blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct IndentationChange {
    /// Whether the line opens a block.
    pub(crate) indent: bool,
    /// The number of blocks the line closes.
    pub(crate) dedents: u32,
    /// What is wrong with the indentation, if anything.
    pub(crate) problem: Option<DiagnosticKind>,
}

impl IndentationStack {
    pub(crate) fn new() -> Self {
        Self {
            levels: vec![Indentation::default()],
        }
    }

    /// Returns the number of blocks open above the outermost.
    pub(crate) fn depth(&self) -> u32 {
        u32::try_from(self.levels.len() - 1).unwrap_or(u32::MAX)
    }

    fn top(&self) -> Indentation {
        self.levels.last().copied().unwrap_or_default()
    }

    /// Applies the indentation of a logical line, as CPython's tokenizer does.
    ///
    /// After a problem the blocks are left as a parser can best continue from: a line too
    /// deep opens no block, and a dedent to an unknown column closes the blocks it passes.
    pub(crate) fn apply(&mut self, line: Indentation) -> IndentationChange {
        let mut change = IndentationChange::default();
        let top = self.top();
        match line.column.cmp(&top.column) {
            Ordering::Equal => {
                if line.alternate_column != top.alternate_column {
                    change.problem = Some(DiagnosticKind::InconsistentTabs);
                }
            }
            Ordering::Greater => {
                if self.levels.len() > MAX_INDENTATION_LEVELS {
                    change.problem = Some(DiagnosticKind::TooManyIndentationLevels);
                    return change;
                }
                if line.alternate_column <= top.alternate_column {
                    change.problem = Some(DiagnosticKind::InconsistentTabs);
                }
                self.levels.push(line);
                change.indent = true;
            }
            Ordering::Less => {
                while self.levels.len() > 1 && line.column < self.top().column {
                    self.levels.pop();
                    change.dedents += 1;
                }
                let top = self.top();
                if line.column != top.column {
                    change.problem = Some(DiagnosticKind::InconsistentDedent);
                } else if line.alternate_column != top.alternate_column {
                    change.problem = Some(DiagnosticKind::InconsistentTabs);
                }
            }
        }
        change
    }

    /// Closes every block, at the end of the input; returns how many were open.
    pub(crate) fn close_all(&mut self) -> u32 {
        let depth = self.depth();
        self.levels.truncate(1);
        depth
    }
}

/// An opening bracket that is still open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OpenBracket {
    pub(crate) character: char,
    pub(crate) span: Span,
    pub(crate) line: u32,
}

/// The brackets open around the cursor, innermost last. Inside them newlines do not end
/// the logical line (LR 2.1.6).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Brackets {
    open: Vec<OpenBracket>,
}

impl Brackets {
    pub(crate) fn is_empty(&self) -> bool {
        self.open.is_empty()
    }

    pub(crate) fn innermost(&self) -> Option<OpenBracket> {
        self.open.last().copied()
    }

    /// Opens a bracket, or returns the diagnostic when 200 are open already.
    pub(crate) fn open(&mut self, bracket: OpenBracket) -> Result<(), DiagnosticKind> {
        if self.open.len() >= MAX_OPEN_BRACKETS {
            return Err(DiagnosticKind::TooManyNestedBrackets);
        }
        self.open.push(bracket);
        Ok(())
    }

    /// Closes the innermost bracket and returns it.
    pub(crate) fn close(&mut self) -> Option<OpenBracket> {
        self.open.pop()
    }

    /// Returns the bracket at `index` among the innermost `opened` brackets, outermost first.
    pub(crate) fn opened_inside(&self, opened: u32, index: u32) -> Option<OpenBracket> {
        let first = self.open.len().checked_sub(opened as usize)?;
        self.open.get(first + index as usize).copied()
    }

    /// Closes the innermost `count` brackets.
    pub(crate) fn close_innermost(&mut self, count: u32) {
        let keep = self.open.len().saturating_sub(count as usize);
        self.open.truncate(keep);
    }

    /// Closes every bracket.
    pub(crate) fn clear(&mut self) {
        self.open.clear();
    }
}

/// Returns the closing bracket that matches an opening one.
pub(crate) const fn closing_of(opening: char) -> char {
    match opening {
        '(' => ')',
        '[' => ']',
        _ => '}',
    }
}
