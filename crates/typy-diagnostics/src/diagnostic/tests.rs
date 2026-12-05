use super::{Diagnostic, Help, Severity};
use crate::code::Code;

#[test]
fn an_error_and_a_warning_keep_their_parts() {
    let error = Diagnostic::error(Code::UNDEFINED_NAME, "name 'x' is not defined", 4..5);
    assert_eq!(error.code(), Code::UNDEFINED_NAME);
    assert_eq!(error.severity(), Severity::Error);
    assert_eq!(error.message(), "name 'x' is not defined");
    assert_eq!(error.span(), 4..5);
    assert_eq!(error.span_label(), None);
    assert_eq!(error.labels(), []);
    assert_eq!(error.help(), None);
    let warning = Diagnostic::warning(Code::SYNTAX_WARNING, "invalid escape sequence '\\d'", 0..2);
    assert_eq!(warning.severity(), Severity::Warning);
}

#[test]
fn labels_keep_their_order_and_a_help_its_replacement() {
    let diagnostic = Diagnostic::error(Code::TYPE_CHANGED, "'total' changes type", 20..26)
        .with_span_label("a str")
        .with_label(4..9, "its type is fixed here")
        .with_label(30..31, "read here")
        .with_help(Help::replace("write it as an int", 20..26, "0"));
    assert_eq!(diagnostic.span_label(), Some("a str"));
    let labels: Vec<(std::ops::Range<u32>, &str)> = diagnostic
        .labels()
        .iter()
        .map(|label| (label.span(), label.message()))
        .collect();
    assert_eq!(
        labels,
        [(4..9, "its type is fixed here"), (30..31, "read here")]
    );
    let help = diagnostic.help().expect("a help");
    assert_eq!(help.message(), "write it as an int");
    assert_eq!(help.replacement(), Some((20..26, "0")));
    assert_eq!(Help::new("annotate it").replacement(), None);
}

#[test]
fn a_severity_is_written_as_the_header_names_it() {
    assert_eq!(Severity::Error.to_string(), "error");
    assert_eq!(Severity::Warning.to_string(), "warning");
}

#[test]
fn an_error_without_a_place_points_at_no_bytes() {
    let error = Diagnostic::error_without_place(Code::SOURCE_UNREADABLE, "gone.py: not found");
    assert_eq!(
        (error.severity(), error.span(), error.is_placed()),
        (Severity::Error, 0..0, false)
    );
    assert!(Diagnostic::error(Code::SYNTAX_ERROR, "invalid syntax", 3..4).is_placed());
}
