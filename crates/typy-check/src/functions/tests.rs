use crate::builtins::Builtins;
use crate::tests::{check, refusal};

/// Returns the built-ins TyPy ships.
fn builtins() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

/// Returns the codes and messages of every diagnostic of `text`.
fn refusals(text: &str) -> Vec<(String, String)> {
    check(text, &builtins())
        .expect_err("refused")
        .into_iter()
        .map(|(code, message, _)| (code, message))
        .collect()
}

#[test]
fn a_function_has_its_parameters_locals_result_and_body() {
    let text = "def add(left: int, /, right: int, *, scale: int) -> int:\n    \
                total = left + right\n    \
                total += scale\n    \
                return total\n\
                print(add(1, scale=3, right=2))\n";
    assert_eq!(
        check(text, &builtins()),
        Ok("Function add -> int\n  \
            Parameter left : int\n  \
            Parameter right : int\n  \
            Parameter scale : int\n  \
            Local total : int\n  \
            Assign total\n    \
            BinaryOp builtins.int.__add__ overload 0 : int\n      \
            Local left : int\n      \
            Local right : int\n  \
            Assign total\n    \
            BinaryOp builtins.int.__add__ overload 0 : int\n      \
            Local total : int\n      \
            Local scale : int\n  \
            Return\n    \
            Local total : int\n\
            Expr\n  \
            Call builtins.print overload 0 : None\n    \
            Call add : int\n      \
            Constant 1 : int\n      \
            Constant 3 : int\n      \
            Constant 2 : int\n      \
            fills 0, 2, 1\n    \
            fills [0], default, default\n"
            .to_owned())
    );
}

#[test]
fn a_function_reads_module_variables_and_calls_one_defined_after_it() {
    let text = "base = 1\n\
                def outer() -> int:\n    return inner() + base\n\
                def inner() -> int:\n    return base\n\
                def show() -> None:\n    print(outer())\n    return\n\
                show()\n";
    let dump = check(text, &builtins()).expect("accepted");
    assert!(
        dump.contains("Function outer -> int\n  Return\n    BinaryOp"),
        "{dump}"
    );
    assert!(dump.contains("      Call inner : int\n"), "{dump}");
    assert!(dump.contains("    Global base : int\n"), "{dump}");
    assert!(dump.contains("Function show -> None\n  Expr\n"), "{dump}");
}

#[test]
fn a_part_of_a_signature_a_later_release_plans_is_refused() {
    let cases = [
        (
            "@cache\ndef f() -> int:\n    return 1\n",
            "decorators are planned for TyPy 0.9",
        ),
        (
            "def f[T](x: int) -> int:\n    return x\n",
            "type parameters are planned for TyPy 0.8",
        ),
        (
            "def f(*rest: int) -> int:\n    return 1\n",
            "*args parameters are planned for TyPy 0.6",
        ),
        (
            "def f(**rest: int) -> int:\n    return 1\n",
            "**kwargs parameters are planned for TyPy 0.6",
        ),
        (
            "def f(x: int = -1) -> int:\n    return x\n",
            "default values other than constants are planned for TyPy 0.9",
        ),
        (
            "def f(*, x: int = len('a')) -> int:\n    return x\n",
            "default values other than constants are planned for TyPy 0.9",
        ),
        (
            "def f(x: list[int]) -> int:\n    return 1\n",
            "values of type 'list' are planned for TyPy 0.6",
        ),
        (
            "def f() -> None:\n    def g() -> None:\n        print(1)\n",
            "nested functions are planned for TyPy 0.9",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusals(text)[0],
            ("TY7000".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_parameter_or_a_result_without_an_annotation_is_refused() {
    assert_eq!(
        refusal("def f(count) -> int:\n    return 1\n", &builtins()),
        (
            "TY2003".to_owned(),
            "parameter 'count' of f() has no annotation".to_owned()
        )
    );
    for text in [
        "def f(count: int):\n    print(count)\n",
        "def f(count: int):\n    return count\n",
        "def f(count: int):\n    return\n",
    ] {
        assert_eq!(
            refusal(text, &builtins()),
            (
                "TY2003".to_owned(),
                "f() has no return annotation".to_owned()
            ),
            "{text:?}"
        );
    }
}

#[test]
fn a_function_s_name_keeps_the_type_its_def_fixed() {
    let cases = [
        (
            "def f() -> None:\n    return\ndef f() -> None:\n    return\n",
            "'f' is a function here, and is defined again",
        ),
        (
            "def f() -> None:\n    return\nf = 1\n",
            "'f' is a function here, and is assigned",
        ),
        (
            "def f() -> None:\n    return\nf: int = 1\n",
            "'f' is a function here, and is annotated",
        ),
        (
            "f = 1\ndef f() -> None:\n    return\n",
            "'f' is a variable here, and is defined as a function",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &builtins()),
            ("TY2005".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_result_of_another_type_or_an_end_without_return_is_refused() {
    let cases = [
        (
            "def f() -> int:\n    return print()\n",
            "TY2001",
            "the result of f() has type 'None', where 'int' is expected",
        ),
        (
            "def f() -> int:\n    return\n",
            "TY2001",
            "the result of f() has type 'None', where 'int' is expected",
        ),
        (
            "def f() -> int:\n    print(1)\n",
            "TY2008",
            "f() can reach its end, which returns None, and is declared to return int",
        ),
        ("return\n", "TY0001", "'return' outside function"),
    ];
    for (text, code, message) in cases {
        assert_eq!(
            refusal(text, &builtins()),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_local_is_read_after_its_assignment_and_keeps_its_type() {
    let cases = [
        (
            "def f() -> int:\n    print(total)\n    total = 1\n    return total\n",
            "TY2007",
            "cannot access local variable 'total' where it is not associated with a value",
        ),
        (
            "def f(count: int) -> int:\n    count = print()\n    return 1\n",
            "TY2005",
            "'count' is an int here, and is assigned None",
        ),
        (
            "def f() -> None:\n    value = 1\n    value()\n",
            "TY2002",
            "'int' object is not callable",
        ),
        (
            "def f() -> None:\n    print = 1\n    print(2)\n",
            "TY2002",
            "'int' object is not callable",
        ),
        (
            "def f() -> int:\n    return 1\nsame = f\n",
            "TY7000",
            "functions as values are planned for TyPy 0.9",
        ),
    ];
    for (text, code, message) in cases {
        assert_eq!(
            refusal(text, &builtins()),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_call_whose_reach_is_bound_later_is_refused_with_cpython_s_message() {
    let cases = [
        (
            "print(f())\ndef f() -> int:\n    return 1\n",
            "name 'f' is not defined",
        ),
        (
            "def f() -> int:\n    return base\nprint(f())\nbase = 1\n",
            "name 'base' is not defined",
        ),
        (
            "base = 1\ndef f() -> int:\n    return g()\nprint(f())\ndef g() -> int:\n    return base\n",
            "name 'g' is not defined",
        ),
        (
            "def f() -> int:\n    return g()\ndef g() -> int:\n    return base\nprint(f())\nbase: int\n",
            "name 'base' is not defined",
        ),
        (
            "def f() -> int:\n    return f()\ndef g() -> int:\n    return f() + later\nprint(g())\nlater = 1\n",
            "name 'later' is not defined",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &builtins()),
            ("TY2007".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
    assert_eq!(
        check(
            "def f() -> int:\n    return f()\nbase = 1\nprint(f())\n",
            &builtins()
        )
        .map(|dump| dump.contains("Call f : int")),
        Ok(true)
    );
}

#[test]
fn a_call_of_a_function_whose_def_is_refused_is_not_reported_again() {
    assert_eq!(
        refusals("def f(count) -> int:\n    return count\nprint(f(1))\n"),
        [(
            "TY2003".to_owned(),
            "parameter 'count' of f() has no annotation".to_owned()
        )]
    );
}

#[test]
fn a_call_of_a_function_with_wrong_arguments_is_refused_with_cpython_s_message() {
    let text = "def double(value: int) -> int:\n    return value + value\n";
    assert_eq!(
        refusal(&format!("{text}print(double(1, 2))\n"), &builtins()),
        (
            "TY2006".to_owned(),
            "double() takes 1 positional argument but 2 were given".to_owned()
        )
    );
    assert_eq!(
        refusal(&format!("{text}print(double(print()))\n"), &builtins()).0,
        "TY2001"
    );
}

#[test]
fn a_refused_argument_or_result_is_reported_once() {
    let cases = [
        "def f(value: int) -> int:\n    return value\nprint(f(missing))\n",
        "def f() -> int:\n    return missing\n",
    ];
    for text in cases {
        assert_eq!(
            refusals(text),
            [(
                "TY2004".to_owned(),
                "name 'missing' is not defined".to_owned()
            )],
            "{text:?}"
        );
    }
}

#[test]
fn a_constant_default_lets_a_call_leave_its_parameter_out() {
    let text = "def f(a: int, b: float = 2, *, c: str = 'x', d: bool = True) -> None:\n    \
                print(a, b, c, d)\n\
                f(1)\nf(1, 2.5, c='y')\n";
    let dump = check(text, &builtins()).expect("accepted");
    for part in [
        "Parameter a : int\n",
        "Parameter b : float with a default\n",
        "Parameter c : str with a default\n",
        "fills 0, default, default, default\n",
    ] {
        assert!(dump.contains(part), "{part}{dump}");
    }
    assert_eq!(
        refusals("def f(x: int = 'a') -> int:\n    return x\n"),
        [(
            "TY2001".to_owned(),
            "the default of parameter 'x' of f() has type 'str', where 'int' is expected"
                .to_owned()
        )]
    );
    assert_eq!(
        refusal("def f(x: int = 1j) -> int:\n    return x\n", &builtins()).0,
        "TY7000"
    );
}
