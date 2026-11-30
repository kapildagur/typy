//! The lexer reports each lexical error and warning with CPython 3.15's class, message and line.

#[path = "support/diagnostic_cases.rs"]
mod diagnostic_cases;

use typy_lexer::{LineIndex, Severity, Source, tokenize};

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
        let line = LineIndex::new(&case.source)
            .position(&case.source, diagnostic.span().start())
            .line;
        let actual = (diagnostic.kind().class().name(), diagnostic.message(), line);
        if actual != (case.class, case.message.to_owned(), case.line) {
            mismatches.push(format!(
                "{:?}: expected {:?}, found {actual:?}",
                case.source,
                (case.class, case.message, case.line)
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
