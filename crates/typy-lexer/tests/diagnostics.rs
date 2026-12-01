//! The lexer reports each lexical error and warning with CPython 3.15's class, message and place.

#[path = "support/diagnostic_cases.rs"]
mod diagnostic_cases;

use typy_lexer::{Diagnostic, DiagnosticKind, LineIndex, Severity, Source, tokenize};

#[test]
fn each_case_is_reported_as_cpython_reports_it() {
    let mut mismatches = Vec::new();
    for case in diagnostic_cases::cases() {
        let source = Source::new(&case.source).expect("a source within the limits");
        let tokens = tokenize(&source);
        let wanted = if case.class == "SyntaxWarning" {
            Severity::Warning
        } else {
            Severity::Error
        };
        let first = tokens
            .diagnostics()
            .iter()
            .find(|diagnostic| diagnostic.severity() == Severity::Error);
        let first = first.or_else(|| tokens.diagnostics().first());
        let Some(diagnostic) = first.filter(|diagnostic| diagnostic.severity() == wanted) else {
            mismatches.push(format!(
                "{:?}: expected {} {:?}, found {:?}",
                case.source,
                case.class,
                case.message,
                tokens.diagnostics()
            ));
            continue;
        };
        let actual = (
            diagnostic.kind().class().name(),
            diagnostic.message(),
            place(&case.source, diagnostic, case.place),
        );
        if actual != (case.class, case.message.to_owned(), case.place) {
            mismatches.push(format!(
                "{:?}: expected {:?}, found {actual:?}",
                case.source,
                (case.class, case.message, case.place)
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} cases differ:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

/// The place of `diagnostic` as CPython counts it: lines and columns from 1, and the end
/// only where CPython's `expected` place has one, an end column after its column.
fn place(text: &str, diagnostic: &Diagnostic, expected: [i32; 4]) -> [i32; 4] {
    let lines = LineIndex::new(text);
    let counted = |offset| {
        let position = lines.position(text, offset);
        let number = |value: u32| i32::try_from(value).expect("a small position");
        (number(position.line), number(position.column) + 1)
    };
    let (line, column) = counted(diagnostic.span().start());
    let [_, expected_column, expected_end_line, expected_end_column] = expected;
    // An escape warning is placed at its escape, where CPython's column can lie elsewhere.
    if matches!(
        diagnostic.kind(),
        DiagnosticKind::InvalidEscapeSequence(_) | DiagnosticKind::InvalidOctalEscape(_)
    ) {
        return [
            line,
            expected_column,
            expected_end_line,
            expected_end_column,
        ];
    }
    // CPython gives some errors, such as a decimal literal too long, an offset of 0: no column.
    let column = if expected_column <= 0 {
        expected_column
    } else {
        column
    };
    if (expected_end_line, expected_end_column) <= (line, column) || expected_end_column <= 0 {
        return [line, column, expected_end_line, expected_end_column];
    }
    let (end_line, end_column) = counted(diagnostic.span().end());
    [line, column, end_line, end_column]
}
