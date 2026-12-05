//! The text form of a diagnostic, as a terminal shows it: the header, the location, each
//! line a span touches with its underlines, and the help.

mod lines;
#[cfg(test)]
mod tests;

use std::fmt::Write as _;

use crate::diagnostic::Diagnostic;
use lines::{Lines, expand, width};

/// A span to underline on the line it starts on: `^` for the diagnostic's own span, `-`
/// for a label.
struct Mark<'diagnostic> {
    start: usize,
    end: usize,
    primary: bool,
    message: Option<&'diagnostic str>,
}

/// Returns `diagnostic` as text, for the file at `path` whose source is `text`. A
/// diagnostic that points at no bytes of the source is its header and its help alone.
#[must_use]
pub fn render(diagnostic: &Diagnostic, path: &str, text: &str) -> String {
    let mut out = format!(
        "{}[{}]: {}\n",
        diagnostic.severity(),
        diagnostic.code(),
        diagnostic.message()
    );
    if !diagnostic.is_placed() {
        if let Some(help) = diagnostic.help() {
            let _ = writeln!(out, " = help: {}", help.message());
        }
        return out;
    }
    let lines = Lines::new(text);
    let span = diagnostic.span();
    let mut marks = vec![Mark {
        start: lines.clamp(span.start),
        end: lines.clamp(span.end),
        primary: true,
        message: diagnostic.span_label(),
    }];
    marks.extend(diagnostic.labels().iter().map(|label| Mark {
        start: lines.clamp(label.span().start),
        end: lines.clamp(label.span().end),
        primary: false,
        message: Some(label.message()),
    }));
    let replacement = diagnostic.help().and_then(|help| help.replacement());
    let corrected = replacement.map(|(span, with)| {
        let start = lines.clamp(span.start);
        let line = lines.line_of(start);
        let line_start = lines.start(line);
        let original = lines.text(line);
        let end = (lines.clamp(span.end) - line_start).min(original.len());
        let start = start - line_start;
        (
            line,
            format!("{}{with}{}", &original[..start], &original[end..]),
        )
    });
    let shown = shown_lines(&lines, &marks);
    let last = shown
        .iter()
        .chain(corrected.iter().map(|(line, _)| line))
        .max();
    let gutter = (last.copied().unwrap_or(0) + 1).to_string().len();
    let pad = " ".repeat(gutter);
    let start = marks[0].start;
    let line = lines.line_of(start);
    let column = lines.text(line)[..start - lines.start(line)]
        .chars()
        .count()
        + 1;
    let _ = writeln!(out, "{pad}--> {path}:{}:{column}", line + 1);
    let _ = writeln!(out, "{pad} |");
    let mut previous: Option<usize> = None;
    for &line in &shown {
        if previous.is_some_and(|previous| line - previous > 1) {
            out.push_str("...\n");
        }
        previous = Some(line);
        write_line(&mut out, gutter, line + 1, lines.text(line));
        write_marks(&mut out, &pad, &lines, line, &marks);
    }
    if let Some(help) = diagnostic.help() {
        let _ = writeln!(out, "{pad} |");
        let _ = writeln!(out, "{pad} = help: {}", help.message());
        if let Some((line, text)) = corrected {
            let _ = writeln!(out, "{pad} |");
            write_line(&mut out, gutter, line + 1, &text);
        }
    }
    out
}

/// Returns, in order, the lines to show: each line a mark starts on, and a single line
/// between two of them, which shows more than a gap of `...` would.
fn shown_lines(lines: &Lines<'_>, marks: &[Mark<'_>]) -> Vec<usize> {
    let mut shown: Vec<usize> = marks.iter().map(|mark| lines.line_of(mark.start)).collect();
    shown.sort_unstable();
    shown.dedup();
    let gaps: Vec<usize> = shown
        .windows(2)
        .filter(|pair| pair[1] - pair[0] == 2)
        .map(|pair| pair[0] + 1)
        .collect();
    shown.extend(gaps);
    shown.sort_unstable();
    shown
}

/// Writes a numbered line of the source, its tabs expanded.
fn write_line(out: &mut String, gutter: usize, number: usize, text: &str) {
    let text = expand(text);
    if text.is_empty() {
        let _ = writeln!(out, "{number:>gutter$} |");
    } else {
        let _ = writeln!(out, "{number:>gutter$} | {text}");
    }
}

/// Writes the underline of each mark that starts on `line`, from the left, the
/// diagnostic's own first where two start together. A mark that ends on a later line is
/// underlined to the end of this one.
fn write_marks(out: &mut String, pad: &str, lines: &Lines<'_>, line: usize, marks: &[Mark<'_>]) {
    let mut here: Vec<&Mark<'_>> = marks
        .iter()
        .filter(|mark| lines.line_of(mark.start) == line)
        .collect();
    here.sort_by_key(|mark| (mark.start, !mark.primary));
    let text = lines.text(line);
    let line_start = lines.start(line);
    for mark in here {
        let start = mark.start - line_start;
        let end = (mark.end.max(mark.start) - line_start).min(text.len());
        let indent = " ".repeat(width(&text[..start]));
        let length = width(&text[start..end]).max(1);
        let underline = if mark.primary { "^" } else { "-" }.repeat(length);
        match mark.message {
            Some(message) => {
                let _ = writeln!(out, "{pad} | {indent}{underline} {message}");
            }
            None => {
                let _ = writeln!(out, "{pad} | {indent}{underline}");
            }
        }
    }
}
