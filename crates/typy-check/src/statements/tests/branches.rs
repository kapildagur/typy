//! `if` statements: the truth of their test, each branch checked from the state before
//! the statement, and what is assigned, and whether the path ends, after it.

use super::builtins;
use crate::tests::{check, checked, stub};

/// Returns the refusals of `text` as their codes and messages, in order.
fn refusals(text: &str) -> Vec<(String, String)> {
    check(text, &builtins())
        .expect_err("refused")
        .into_iter()
        .map(|(code, message, _)| (code, message))
        .collect()
}

#[test]
fn an_if_reads_its_test_for_its_truth_and_checks_each_branch() {
    let dump = check(
        "def f(n: int, flag: bool) -> None:\n    \
             if n:\n        \
                 print(n)\n    \
             elif flag:\n        \
                 print(1)\n    \
             else:\n        \
                 pass\n    \
             if None:\n        \
                 print(2)\n",
        &builtins(),
    )
    .expect("accepted");
    assert!(
        dump.contains(
            "  If\n    \
             Truth builtins.int.__bool__ overload 0 : bool\n      \
             Local n : int\n    \
             Then\n      \
             Expr\n"
        ),
        "{dump}"
    );
    assert!(
        dump.contains("    Else\n      If\n        Local flag : bool\n        Then\n"),
        "{dump}"
    );
    assert!(
        dump.contains("Truth builtins.NoneType.__bool__ overload 0 : bool\n      Constant None"),
        "{dump}"
    );
}

#[test]
fn the_truth_of_a_str_is_whether_its_length_is_not_zero() {
    let dump = check(
        "def f(s: str) -> None:\n    if s:\n        print(1)\n",
        &builtins(),
    )
    .expect("accepted");
    assert!(
        dump.contains("Truth builtins.str.__len__ overload 0 : bool\n      Local s : str"),
        "{dump}"
    );
}

#[test]
fn the_truth_of_a_class_with_neither_bool_nor_len_is_planned() {
    let builtins = stub("class str:\n    pass\n");
    assert_eq!(
        check(
            "def f(s: str) -> None:\n    if s:\n        pass\n",
            &builtins
        )
        .expect_err("refused")
        .into_iter()
        .map(|(code, message, _)| (code, message))
        .collect::<Vec<_>>(),
        [(
            "TY7000".to_owned(),
            "the truth of 'str' values is planned for TyPy 0.11".to_owned()
        )]
    );
}

#[test]
fn a_variable_assigned_on_every_path_is_assigned_after_the_if() {
    let accepted = [
        "def f(n: int) -> int:\n    if n:\n        x = 1\n    else:\n        x = 2\n    return x\n",
        "def f(n: int) -> int:\n    if n:\n        return 1\n    else:\n        x = 2\n    return x\n",
        "def f(n: int) -> int:\n    if n:\n        return 1\n    return 2\n",
        "def f(n: int) -> int:\n    if n:\n        return 1\n    else:\n        return 2\n",
        "n = 1\nif n:\n    x = 1\nelse:\n    x = 2\nprint(x)\n",
    ];
    for text in accepted {
        assert!(check(text, &builtins()).is_ok(), "{text:?}");
    }
}

#[test]
fn a_variable_a_branch_leaves_unassigned_is_refused_where_it_is_read() {
    assert_eq!(
        refusals(
            "def f(n: int) -> int:\n    if n:\n        print(n)\n    else:\n        x = 1\n    \
             return x\n"
        )
        .len(),
        1
    );
    assert_eq!(
        refusals("def f(n: int) -> int:\n    if n:\n        x = 1\n    return x\n"),
        [(
            "TY2007".to_owned(),
            "cannot access local variable 'x' where it is not associated with a value".to_owned()
        )]
    );
    for text in [
        "n = 1\nif n:\n    x = 1\nprint(x)\n",
        "n = 1\nif n:\n    print(n)\nelse:\n    x = 2\nprint(x)\n",
    ] {
        assert_eq!(
            refusals(text),
            [("TY2007".to_owned(), "name 'x' is not defined".to_owned())],
            "{text:?}"
        );
    }
    // A call after the `if` reaches a module variable one branch leaves unassigned.
    assert_eq!(
        refusals(
            "def show() -> None:\n    print(x)\n\n\
             n = 1\nx = 0\nif n:\n    x = 1\nshow()\n\
             if n:\n    y = 2\n\
             def later() -> None:\n    print(y)\n\
             later()\n"
        ),
        [("TY2007".to_owned(), "name 'y' is not defined".to_owned())]
    );
}

#[test]
fn a_function_that_returns_a_value_must_return_on_every_path() {
    assert_eq!(
        refusals("def f(n: int) -> int:\n    if n:\n        return 1\n"),
        [(
            "TY2008".to_owned(),
            "f() can reach its end, which returns None, and is declared to return int".to_owned()
        )]
    );
}

#[test]
fn a_def_in_a_branch_is_planned_and_a_refused_test_still_checks_its_branches() {
    assert_eq!(
        refusals("n = 1\nif n:\n    def f() -> None:\n        pass\n"),
        [(
            "TY7000".to_owned(),
            "functions defined in an if statement or a loop are planned for TyPy 0.9".to_owned()
        )]
    );
    assert_eq!(
        refusals("if x:\n    print(y)\n"),
        [
            ("TY2004".to_owned(), "name 'x' is not defined".to_owned()),
            ("TY2004".to_owned(), "name 'y' is not defined".to_owned()),
        ]
    );
}

#[test]
fn a_return_value_in_a_branch_keeps_the_none_help_off_a_missing_annotation() {
    let help = |text: &str| {
        let diagnostics = checked(text, &builtins()).expect_err("refused");
        assert_eq!(diagnostics[0].message(), "f() has no return annotation");
        diagnostics[0].help().is_some()
    };
    assert!(!help(
        "def f(n: int):\n    if n:\n        return 1\n    return 2\n"
    ));
    assert!(help(
        "def f(n: int):\n    if n:\n        return\n    print(n)\n"
    ));
}
