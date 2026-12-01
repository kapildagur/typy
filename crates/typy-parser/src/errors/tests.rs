use typy_lexer::Span;

use super::{ErrorClass, SyntaxError};

#[test]
fn each_class_has_the_name_of_cpython_s_exception() {
    for (class, name) in [
        (ErrorClass::SyntaxError, "SyntaxError"),
        (ErrorClass::IndentationError, "IndentationError"),
        (ErrorClass::TabError, "TabError"),
        (ErrorClass::MemoryError, "MemoryError"),
    ] {
        assert_eq!(class.name(), name);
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
