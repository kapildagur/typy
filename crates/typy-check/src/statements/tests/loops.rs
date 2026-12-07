//! `while`, `break` and `continue`: the truth of the test, the body checked from the
//! state before the loop, and what is assigned after it, by the paths that leave it.

use super::builtins;
use crate::tests::{check, checked};

/// Returns the refusals of `text` as their codes and messages, in order.
fn refusals(text: &str) -> Vec<(String, String)> {
    check(text, &builtins())
        .expect_err("refused")
        .into_iter()
        .map(|(code, message, _)| (code, message))
        .collect()
}

#[test]
fn a_while_reads_its_test_for_its_truth_and_checks_its_body_and_else() {
    let dump = check(
        "def f(n: int) -> None:\n    \
             while n:\n        \
                 n = n - 1\n        \
                 if n == 3:\n            \
                     continue\n        \
                 if n == 1:\n            \
                     break\n    \
             else:\n        \
                 print(n)\n",
        &builtins(),
    )
    .expect("accepted");
    for part in [
        "  While\n    Truth builtins.int.__bool__ overload 0 : bool\n      Local n : int\n    Do\n",
        "        Then\n          Continue\n",
        "        Then\n          Break\n    Else\n      Expr\n",
    ] {
        assert!(dump.contains(part), "{part}{dump}");
    }
}

#[test]
fn a_variable_every_path_out_of_the_loop_assigns_is_assigned_after_it() {
    let accepted = [
        "def f(n: int) -> int:\n    x = 0\n    while n:\n        x = n\n        n = n - 1\n    \
         return x\n",
        "def f(n: int) -> int:\n    while True:\n        x = n\n        break\n    return x\n",
        "def f(n: int) -> int:\n    while n:\n        x = 1\n        break\n    else:\n        \
         x = 2\n    return x\n",
        "def f(n: int) -> int:\n    while True:\n        if n:\n            return 1\n",
        "def f() -> int:\n    while True:\n        pass\n",
        "n = 2\nwhile True:\n    x = n\n    break\nprint(x)\n",
        "n = 2\nwhile n:\n    n = n - 1\n    continue\nprint(n)\n",
        "n = 3\nwhile n:\n    if n == 1:\n        break\n    else:\n        n = n - 1\nprint(n)\n",
    ];
    for text in accepted {
        assert!(check(text, &builtins()).is_ok(), "{text:?}");
    }
}

#[test]
fn a_variable_a_path_out_of_the_loop_leaves_unassigned_is_refused_where_it_is_read() {
    for (text, message) in [
        (
            "def f(n: int) -> int:\n    while n:\n        x = n\n        n = n - 1\n    return x\n",
            "cannot access local variable 'x' where it is not associated with a value",
        ),
        (
            "def f(n: int) -> int:\n    while n:\n        if n == 2:\n            break\n        \
             x = n\n        n = n - 1\n    else:\n        x = 0\n    return x\n",
            "cannot access local variable 'x' where it is not associated with a value",
        ),
        (
            "n = 2\nwhile n:\n    x = n\n    n = n - 1\nprint(x)\n",
            "name 'x' is not defined",
        ),
    ] {
        assert_eq!(
            refusals(text),
            [("TY2007".to_owned(), message.to_owned())],
            "{text:?}"
        );
    }
}

#[test]
fn a_loop_whose_test_can_turn_false_lets_a_function_reach_its_end() {
    for text in [
        "def f(n: int) -> int:\n    while n:\n        return 1\n",
        "def f() -> int:\n    while False:\n        return 1\n",
    ] {
        assert_eq!(
            refusals(text),
            [(
                "TY2008".to_owned(),
                "f() can reach its end, which returns None, and is declared to return int"
                    .to_owned()
            )],
            "{text:?}"
        );
    }
}

#[test]
fn a_return_value_in_a_loop_keeps_the_none_help_off_a_missing_annotation() {
    for text in [
        "def f(n: int):\n    while n:\n        return 1\n    return 2\n",
        "def f(n: int):\n    while n:\n        n = n - 1\n    else:\n        return 1\n    \
         return 2\n",
    ] {
        let diagnostics = checked(text, &builtins()).expect_err("refused");
        assert_eq!(diagnostics[0].message(), "f() has no return annotation");
        assert!(diagnostics[0].help().is_none(), "{text:?}");
    }
}

#[test]
fn break_and_continue_outside_a_loop_and_a_def_in_a_loop_are_refused() {
    assert_eq!(
        refusals("break\ncontinue\nn = 1\nwhile n:\n    def f() -> None:\n        pass\n"),
        [
            ("TY0001".to_owned(), "'break' outside loop".to_owned()),
            ("TY0001".to_owned(), "'continue' outside loop".to_owned()),
            (
                "TY7000".to_owned(),
                "functions defined in an if statement or a loop are planned for TyPy 0.9"
                    .to_owned()
            ),
        ]
    );
}

#[test]
fn a_refused_test_is_reported_and_the_body_is_checked_all_the_same() {
    assert_eq!(
        refusals("while x:\n    print(y)\n"),
        [
            ("TY2004".to_owned(), "name 'x' is not defined".to_owned()),
            ("TY2004".to_owned(), "name 'y' is not defined".to_owned()),
        ]
    );
}
