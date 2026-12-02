use typy_lexer::{DiagnosticClass, Span};

use super::{ErrorClass, SyntaxError};

#[test]
fn each_class_has_the_name_of_cpython_s_exception() {
    for (class, name) in [
        (ErrorClass::SyntaxError, "SyntaxError"),
        (ErrorClass::IndentationError, "IndentationError"),
        (ErrorClass::TabError, "TabError"),
        (ErrorClass::MemoryError, "MemoryError"),
        (ErrorClass::UnicodeDecodeError, "UnicodeDecodeError"),
        (ErrorClass::ValueError, "ValueError"),
        (ErrorClass::RecursionError, "RecursionError"),
        (ErrorClass::UnicodeEncodeError, "UnicodeEncodeError"),
    ] {
        assert_eq!(class.name(), name);
    }
}

#[test]
fn a_lexical_diagnostic_is_raised_as_the_class_cpython_raises() {
    for (diagnostic, class) in [
        (DiagnosticClass::SyntaxError, ErrorClass::SyntaxError),
        (
            DiagnosticClass::IndentationError,
            ErrorClass::IndentationError,
        ),
        (DiagnosticClass::TabError, ErrorClass::TabError),
        (DiagnosticClass::SyntaxWarning, ErrorClass::SyntaxError),
    ] {
        assert_eq!(
            ErrorClass::of_diagnostic(diagnostic),
            class,
            "{diagnostic:?}"
        );
    }
}

#[test]
fn an_error_displays_as_the_last_line_of_cpython_s_traceback() {
    let error = SyntaxError::new(
        ErrorClass::TabError,
        "inconsistent use of tabs and spaces in indentation".to_owned(),
        Span::new(12, 20),
    );
    assert_eq!(
        error.to_string(),
        "TabError: inconsistent use of tabs and spaces in indentation"
    );
}

#[test]
fn an_error_built_by_a_pass_after_the_parser_gives_back_its_parts() {
    let error = SyntaxError::new(
        ErrorClass::SyntaxError,
        "'return' outside function".to_owned(),
        Span::new(0, 6),
    );
    assert_eq!(error.class(), ErrorClass::SyntaxError);
    assert_eq!(error.message(), "'return' outside function");
    assert_eq!(error.place(), Some(Span::new(0, 6)));
}

#[test]
fn an_error_without_a_place_gives_none() {
    let message =
        "'utf-8' codec can't encode character '\\ud800' in position 0: surrogates not allowed";
    let error = SyntaxError::without_place(ErrorClass::UnicodeEncodeError, message.to_owned());
    assert_eq!(error.class(), ErrorClass::UnicodeEncodeError);
    assert_eq!(error.message(), message);
    assert_eq!(error.place(), None);
}

#[test]
#[expect(
    deprecated,
    reason = "span keeps working through 0.4, as ADR-0034 promises"
)]
fn the_deprecated_span_gives_the_place_or_an_empty_span_at_the_start() {
    let placed = SyntaxError::new(ErrorClass::SyntaxError, "x".to_owned(), Span::new(3, 5));
    assert_eq!(placed.span(), Span::new(3, 5));
    let unplaced = SyntaxError::without_place(ErrorClass::SyntaxError, "x".to_owned());
    assert_eq!(unplaced.span(), Span::new(0, 0));
}
