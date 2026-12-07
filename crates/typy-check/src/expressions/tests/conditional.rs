use super::shipped;
use crate::tests::{check, refusal};

#[test]
fn a_conditional_expression_reads_its_test_and_takes_its_branches_type() {
    let dump = check("x = 1 if 2 else 3\n", &shipped()).expect("accepted");
    assert!(
        dump.contains(
            "Assign x\n  IfExp : int\n    Truth builtins.int.__bool__ overload 0 : bool\n      \
             Constant 2 : int\n    Constant 1 : int\n    Constant 3 : int\n"
        ),
        "{dump}"
    );
}

#[test]
fn branches_of_different_types_are_planned_until_their_values_are() {
    let cases = [
        (
            "x = 1 if 2 else None\n",
            "values of type 'int | None' are planned for TyPy 0.6",
        ),
        (
            "def f(s: str, n: int) -> None:\n    print(1 if n else s)\n",
            "values of type 'int | str' are planned for TyPy 0.8",
        ),
        (
            "x = True if 2 else 3\n",
            "values of type 'bool' where 'int' is expected are planned for TyPy 0.5",
        ),
        (
            "x = 3 if 2 else False\n",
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
fn a_refused_part_is_reported_and_the_others_are_checked() {
    let refusals = check("x = y if z else w\n", &shipped()).expect_err("refused");
    let names: Vec<&str> = refusals
        .iter()
        .map(|(_, message, _)| message.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "name 'y' is not defined",
            "name 'z' is not defined",
            "name 'w' is not defined",
        ]
    );
}

#[test]
fn a_refused_branch_value_refuses_the_expression() {
    for text in ["x = y if 1 else 2\n", "x = 1 if 1 else w\n"] {
        assert_eq!(refusal(text, &shipped()).0, "TY2004", "{text:?}");
    }
}
