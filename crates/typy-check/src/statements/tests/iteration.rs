//! `for` over `range`: the range taken apart, its step, the iterables of a later release
//! and those CPython refuses, the target, and what is assigned after the loop.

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

/// Returns the one refusal of `text`, as its code and message.
fn refusal(text: &str) -> (String, String) {
    let found = refusals(text);
    assert_eq!(found.len(), 1, "{text:?}: {found:?}");
    found[0].clone()
}

#[test]
fn a_for_over_a_range_of_its_stop_binds_an_int_to_its_target() {
    assert_eq!(
        check("for i in range(3):\n    print(i)\n", &builtins()),
        Ok("Variable i : int\n\
            ForRange i\n  \
              Stop\n    \
                Constant 3 : int\n  \
              Do\n    \
                Expr\n      \
                  Call builtins.print overload 0 : None\n        \
                    Global i : int\n        \
                    fills [0], default, default\n"
            .to_owned())
    );
}

#[test]
fn a_for_takes_the_start_the_stop_and_the_step_of_its_range_and_its_else() {
    let dump = check(
        "def f(n: int) -> None:\n    \
             for i in range(n, 0, -2):\n        \
                 if i == 4:\n            \
                     continue\n        \
                 if i == 1:\n            \
                     break\n    \
             else:\n        \
                 print(n)\n    \
             for j in range(1, n):\n        \
                 pass\n",
        &builtins(),
    )
    .expect("accepted");
    for part in [
        "  ForRange i descending\n    Start\n      Local n : int\n    Stop\n      Constant 0 : int\n    \
         Step\n      UnaryOp builtins.int.__neg__ overload 0 : int\n        Constant 2 : int\n    Do\n",
        "        Then\n          Continue\n",
        "        Then\n          Break\n    Else\n      Expr\n",
        "  ForRange j\n    Start\n      Constant 1 : int\n    Stop\n      Local n : int\n    Do\n",
    ] {
        assert!(dump.contains(part), "{part}{dump}");
    }
}

#[test]
fn a_step_other_than_a_non_zero_integer_literal_is_planned() {
    assert!(check("for i in range(9, 0, 3):\n    pass\n", &builtins()).is_ok());
    for step in ["0", "-0", "n", "-n", "~1", "n + 1"] {
        let text = format!("n = 2\nfor i in range(0, 9, {step}):\n    pass\n");
        assert_eq!(
            refusal(&text),
            (
                "TY7000".to_owned(),
                "range() with a step other than a non-zero integer literal is planned for TyPy 0.5"
                    .to_owned()
            ),
            "{step}"
        );
    }
}

#[test]
fn a_range_anywhere_but_the_iterable_of_a_for_is_planned() {
    for (text, message) in [
        (
            "x = range(3)\n",
            "ranges as values are planned for TyPy 0.7",
        ),
        (
            "print(range(3))\n",
            "ranges as values are planned for TyPy 0.7",
        ),
        (
            "for i in range(int(range(2))):\n    pass\n",
            "ranges as values are planned for TyPy 0.7",
        ),
        (
            "def f(r: range) -> None:\n    pass\n",
            "variables of type 'range' are planned for TyPy 0.7",
        ),
        ("x = range\n", "classes as values are planned for TyPy 0.6"),
    ] {
        assert_eq!(
            refusal(text),
            ("TY7000".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn an_iterable_of_a_class_without_iter_is_not_iterable_as_in_cpython() {
    for (text, message) in [
        ("for i in 5:\n    pass\n", "'int' object is not iterable"),
        (
            "for i in True:\n    pass\n",
            "'bool' object is not iterable",
        ),
        (
            "for i in None:\n    pass\n",
            "'NoneType' object is not iterable",
        ),
        (
            "for i in print():\n    pass\n",
            "'NoneType' object is not iterable",
        ),
        (
            "def f(n: int) -> None:\n    for i in n:\n        pass\n",
            "'int' object is not iterable",
        ),
        (
            "def range(n: int) -> int:\n    return n\nfor i in range(3):\n    pass\n",
            "'int' object is not iterable",
        ),
    ] {
        assert_eq!(
            refusal(text),
            ("TY2002".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn an_iterable_whose_iter_a_later_release_plans_is_planned() {
    assert_eq!(
        refusal("def f(s: str) -> None:\n    for c in s:\n        pass\n"),
        (
            "TY7000".to_owned(),
            "for loops over 'str' values are planned for TyPy 0.6".to_owned()
        )
    );
}

#[test]
fn the_arguments_of_a_range_are_checked_as_those_of_a_call() {
    for (text, code, message) in [
        (
            "for i in range():\n    pass\n",
            "TY2001",
            "no overload of range() takes these arguments",
        ),
        (
            "for i in range(True):\n    pass\n",
            "TY7000",
            "values of type 'bool' where 'int' is expected are planned for TyPy 0.5",
        ),
        (
            "range = 3\nfor i in range(3):\n    pass\n",
            "TY2002",
            "'int' object is not callable",
        ),
    ] {
        assert_eq!(
            refusal(text),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn the_target_is_bound_as_an_assignment_binds_it() {
    for (text, code, message) in [
        (
            "for a, b in range(3):\n    pass\n",
            "TY7000",
            "lists, tuples, dicts and sets are planned for TyPy 0.6",
        ),
        (
            "b = True\nfor b in range(3):\n    pass\n",
            "TY2005",
            "'b' is a bool here, and is assigned an int",
        ),
    ] {
        assert_eq!(
            refusal(text),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn the_target_of_a_refused_iterable_is_not_reported_again() {
    assert_eq!(
        refusal("for i in x:\n    print(i)\n"),
        ("TY2004".to_owned(), "name 'x' is not defined".to_owned())
    );
}

#[test]
fn the_target_and_what_the_body_assigns_may_be_unassigned_after_the_loop() {
    for (text, message) in [
        (
            "def f(n: int) -> int:\n    for i in range(n):\n        pass\n    return i\n",
            "cannot access local variable 'i' where it is not associated with a value",
        ),
        (
            "for i in range(2):\n    x = i\nprint(x)\n",
            "name 'x' is not defined",
        ),
    ] {
        assert_eq!(
            refusals(text),
            [("TY2007".to_owned(), message.to_owned())],
            "{text:?}"
        );
    }
    let accepted = "def f(n: int) -> int:\n    for i in range(n):\n        x = i\n        \
                    break\n    else:\n        x = -1\n    return x\n";
    assert!(check(accepted, &builtins()).is_ok());
}

#[test]
fn a_for_whose_range_may_be_empty_lets_a_function_reach_its_end() {
    assert_eq!(
        refusal("def f(n: int) -> int:\n    for i in range(n):\n        return i\n"),
        (
            "TY2008".to_owned(),
            "f() can reach its end, which returns None, and is declared to return int".to_owned()
        )
    );
    for text in [
        "def f(n: int):\n    for i in range(n):\n        return 1\n    return 2\n",
        "def f(n: int):\n    for i in range(n):\n        pass\n    else:\n        return 1\n    \
         return 2\n",
    ] {
        let diagnostics = checked(text, &builtins()).expect_err("refused");
        assert_eq!(diagnostics[0].message(), "f() has no return annotation");
        assert!(diagnostics[0].help().is_none(), "{text:?}");
    }
}
