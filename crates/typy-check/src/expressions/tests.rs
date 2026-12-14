mod boolean;
mod calls;
mod comparisons;
mod conditional;
mod constants;
mod constructors;
mod floats;
mod operators;
mod power;
mod subscripts;
mod unary;

use crate::builtins::Builtins;
use crate::tests::{check, refusal};

/// Returns the built-ins TyPy ships.
pub(super) fn shipped() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

#[test]
fn a_name_nothing_binds_is_refused_with_cpython_s_message() {
    for text in ["x\n", "print(x)\n", "spam()\n"] {
        let name = if text.starts_with("spam") {
            "spam"
        } else {
            "x"
        };
        assert_eq!(
            refusal(text, &shipped()),
            ("TY2004".to_owned(), format!("name '{name}' is not defined"))
        );
    }
}

#[test]
fn a_built_in_used_as_a_value_or_a_class_without_new_called_is_planned() {
    let cases = [
        (
            "print(print)\n",
            "functions as values are planned for TyPy 0.9",
        ),
        ("print(int)\n", "classes as values are planned for TyPy 0.6"),
        ("object()\n", "calls of classes are planned for TyPy 0.11"),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &shipped()),
            ("TY7000".to_owned(), message.to_owned())
        );
    }
}

#[test]
fn a_value_that_is_no_function_is_not_callable_and_a_refused_callee_is_not_reported_again() {
    assert_eq!(
        refusal("(1 + 2)()\n", &shipped()),
        (
            "TY2002".to_owned(),
            "'int' object is not callable".to_owned()
        )
    );
    assert_eq!(
        refusal("None()\n", &shipped()).1,
        "'NoneType' object is not callable"
    );
    assert_eq!(refusal("(1 + x)()\n", &shipped()).0, "TY2004");
    assert_eq!(
        check("print(1)\n", &shipped()).map(|dump| dump.lines().count()),
        Ok(4)
    );
}

#[test]
fn a_built_in_of_python_the_stub_lacks_is_planned_with_its_release() {
    let cases = [
        (
            "print(sorted(1))\n",
            "the built-in 'sorted' is planned for TyPy 0.6",
        ),
        (
            "items = list\n",
            "the built-in 'list' is planned for TyPy 0.6",
        ),
        (
            "raise_me = ValueError\n",
            "the built-in 'ValueError' is planned for TyPy 0.7",
        ),
        (
            "print(id(1))\n",
            "the built-in 'id' is planned for TyPy 0.11",
        ),
        (
            "error: ValueError = 1\n",
            "values of type 'ValueError' are planned for TyPy 0.7",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &shipped()),
            ("TY7000".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}
