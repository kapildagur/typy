use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// A stub with functions of each kind of parameter, an overloaded one, one with an
/// overload a later release plans, and functions that give an `int`, a `str` and `None`.
fn functions() -> Builtins {
    stub(
        "class int: ...\n\
         class str: ...\n\
         @overload\n\
         def low(x: int, /) -> int: ...\n\
         @overload\n\
         @planned(\"0.5\")\n\
         def low(x: str, /) -> str: ...\n\
         def text() -> str: ...\n\
         @overload\n\
         def pick(x: int, /) -> int: ...\n\
         @overload\n\
         def pick(x: None, /) -> None: ...\n\
         def f(a: int, /, b: int, c: int = ..., *, d: int, e: int = ...) -> None: ...\n\
         def g(a: int, b: int, c: int) -> None: ...\n\
         def h(x: int) -> None: ...\n\
         def k() -> None: ...\n\
         def show(*values: object, sep: int = ...) -> None: ...\n\
         def nothing() -> None: ...\n",
    )
}

/// Returns the line of the typed tree that lists what fills each parameter of `text`'s
/// call.
fn fills(text: &str) -> String {
    let dump = check(text, &functions()).expect("accepted");
    dump.lines()
        .find(|line| line.trim_start().starts_with("fills"))
        .expect("a call")
        .trim()
        .to_owned()
}

#[test]
fn arguments_fill_parameters_by_position_then_by_name_then_by_default() {
    assert_eq!(fills("f(1, 2, d=3)\n"), "fills 0, 1, default, 2, default");
    assert_eq!(fills("f(1, b=2, d=3, e=4)\n"), "fills 0, 1, default, 2, 3");
    assert_eq!(fills("show(1, 2, 3)\n"), "fills [0 1 2], default");
    assert_eq!(fills("show()\n"), "fills [], default");
}

#[test]
fn arguments_that_do_not_match_are_refused_with_cpython_s_message() {
    let cases = [
        (
            "f(a=1, b=2, d=3)\n",
            "f() got some positional-only arguments passed as keyword arguments: 'a'",
        ),
        (
            "f(1, 2, 3, 4, d=1)\n",
            "f() takes from 2 to 3 positional arguments but 4 were given",
        ),
        (
            "f(1, 2, b=2, d=1)\n",
            "f() got multiple values for argument 'b'",
        ),
        (
            "f(1, 2, z=1)\n",
            "f() got an unexpected keyword argument 'z'",
        ),
        (
            "f()\n",
            "f() missing 2 required positional arguments: 'a' and 'b'",
        ),
        (
            "f(1, 2)\n",
            "f() missing 1 required keyword-only argument: 'd'",
        ),
        (
            "g()\n",
            "g() missing 3 required positional arguments: 'a', 'b', and 'c'",
        ),
        ("h()\n", "h() missing 1 required positional argument: 'x'"),
        (
            "h(1, 2)\n",
            "h() takes 1 positional argument but 2 were given",
        ),
        ("k(1)\n", "k() takes 0 positional arguments but 1 was given"),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &functions()),
            ("TY2006".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn an_argument_of_a_type_its_parameter_does_not_take_is_refused_where_it_stands() {
    let refusals = check("show(1, sep=nothing())\n", &functions()).expect_err("refused");
    assert_eq!(
        refusals,
        [(
            "TY2001".to_owned(),
            "argument 'sep' of show() has type 'None', where 'int' is expected".to_owned(),
            12..21
        )]
    );
    assert_eq!(
        refusal("h(nothing())\n", &functions()),
        (
            "TY2001".to_owned(),
            "argument 'x' of h() has type 'None', where 'int' is expected".to_owned()
        )
    );
}

#[test]
fn a_call_takes_the_first_overload_that_takes_its_arguments() {
    let dump = check("pick(nothing())\n", &functions()).expect("accepted");
    assert!(
        dump.starts_with("Expr\n  Call builtins.pick overload 1 : None\n"),
        "{dump}"
    );
    assert_eq!(
        refusal("pick(1, 2)\n", &functions()),
        (
            "TY2001".to_owned(),
            "no overload of pick() takes these arguments".to_owned()
        )
    );
}

#[test]
fn arguments_only_a_planned_overload_takes_are_refused_as_planned() {
    assert!(check("low(1)\n", &functions()).is_ok());
    assert_eq!(
        refusal("low(text())\n", &functions()),
        (
            "TY7000".to_owned(),
            "calls of low() with these arguments are planned for TyPy 0.5".to_owned()
        )
    );
    assert_eq!(
        refusal("low(nothing())\n", &functions()),
        (
            "TY2001".to_owned(),
            "argument 'x' of low() has type 'None', where 'int' is expected".to_owned()
        )
    );
    assert_eq!(refusal("low(1, 2)\n", &functions()).0, "TY2006");
}

#[test]
fn a_refused_argument_is_reported_and_the_call_is_not() {
    assert_eq!(refusal("h(x)\n", &functions()).0, "TY2004");
    assert_eq!(refusal("h(x=y)\n", &functions()).0, "TY2004");
}
