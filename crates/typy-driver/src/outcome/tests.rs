use typy_diagnostics::{Code, Diagnostic};

use super::{Outcome, Status};

/// Returns the outcome of `diagnostics`.
fn outcome(diagnostics: Vec<Diagnostic>) -> Outcome {
    Outcome {
        text: String::new(),
        diagnostics,
    }
}

#[test]
fn the_status_is_the_worst_the_diagnostics_give() {
    let warning = Diagnostic::warning(Code::SYNTAX_WARNING, "invalid escape sequence", 0..1);
    let error = Diagnostic::error(Code::SYNTAX_ERROR, "invalid syntax", 0..1);
    let internal = Diagnostic::error_without_place(Code::INTERNAL, "internal error");
    let cases = [
        (vec![], Status::Success),
        (vec![warning.clone()], Status::Success),
        (vec![warning, error.clone()], Status::Failure),
        (vec![error, internal], Status::Internal),
    ];
    for (diagnostics, status) in cases {
        assert_eq!(outcome(diagnostics).status(), status);
    }
}

#[test]
fn each_status_is_an_exit_status_of_the_command() {
    let codes = [Status::Success, Status::Failure, Status::Internal].map(Status::code);
    assert_eq!(codes, [0, 1, 101]);
}
