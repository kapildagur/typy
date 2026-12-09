use super::shipped;
use crate::tests::{check, refusal, stub};

/// Returns the line of the typed tree of `text` that holds the `and` or the `or`.
fn operation(text: &str) -> String {
    let dump = check(text, &shipped()).expect("accepted");
    dump.lines()
        .find(|line| {
            let line = line.trim_start();
            line.starts_with("And") || line.starts_with("Or")
        })
        .expect("an and or an or")
        .trim()
        .to_owned()
}

#[test]
fn a_value_of_and_or_or_is_of_its_operands_type_and_tested_by_its_bool() {
    assert_eq!(
        operation("x = 1 and 2 and 3\n"),
        "And by builtins.int.__bool__ overload 0 : int"
    );
    assert_eq!(operation("x = True or False\n"), "Or : bool");
    assert_eq!(
        operation("print(None and None)\n"),
        "And by builtins.NoneType.__bool__ overload 0 : None"
    );
}

#[test]
fn read_for_its_truth_and_or_or_takes_the_truth_of_each_operand() {
    let dump = check("if 1 and None:\n    print(1)\n", &shipped()).expect("accepted");
    assert!(
        dump.contains(
            "If\n  And : bool\n    Truth builtins.int.__bool__ overload 0 : bool\n      \
             Constant 1 : int\n    Truth builtins.NoneType.__bool__ overload 0 : bool\n"
        ),
        "{dump}"
    );
}

#[test]
fn values_of_different_types_or_without_a_truth_are_planned() {
    let cases = [
        (
            "x = 1 or None\n",
            "values of type 'int | None' are planned for TyPy 0.6",
        ),
        (
            "x = True and 1\n",
            "values of type 'bool' where 'int' is expected are planned for TyPy 0.5",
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

#[test]
fn a_refused_operand_is_reported_and_the_operation_is_not() {
    for text in ["x = y and 1\n", "if 1 or y:\n    print(1)\n"] {
        assert_eq!(refusal(text, &shipped()).0, "TY2004", "{text:?}");
    }
}

#[test]
fn and_or_of_a_class_with_neither_bool_nor_len_is_planned() {
    let builtins = stub("class str:\n    pass\n");
    assert_eq!(
        refusal("def f(s: str) -> str:\n    return s or s\n", &builtins),
        (
            "TY7000".to_owned(),
            "the truth of 'str' values is planned for TyPy 0.5".to_owned()
        )
    );
}
