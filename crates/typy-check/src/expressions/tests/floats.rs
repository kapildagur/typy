use crate::builtins::Builtins;
use crate::tests::{check, refusal};

/// Returns the built-ins TyPy ships.
fn shipped() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

#[test]
fn a_float_constant_is_a_float_which_minus_and_abs_take() {
    let dump = check("print(1.5, -2.5, +1e16, abs(-0.0))\n", &shipped()).expect("accepted");
    for part in [
        "    Constant 1.5 : float\n",
        "    UnaryOp builtins.float.__neg__ overload 0 : float\n      Constant 2.5 : float\n",
        "    UnaryOp builtins.float.__pos__ overload 0 : float\n      Constant 1e16 : float\n",
        "    Call builtins.abs overload 1 : float\n",
    ] {
        assert!(dump.contains(part), "{part}{dump}");
    }
}

#[test]
fn a_variable_a_parameter_and_a_result_hold_a_float() {
    let text = "def halved(value: float) -> float:\n    return value\n\
                total = 0.5\ntotal = halved(total)\nprint(total)\n";
    let dump = check(text, &shipped()).expect("accepted");
    for part in [
        "Function halved -> float\n  Parameter value : float\n",
        "Variable total : float\n",
    ] {
        assert!(dump.contains(part), "{part}{dump}");
    }
}

#[test]
fn an_int_where_a_float_is_expected_and_float_arithmetic_are_planned() {
    let cases = [
        (
            "total: float = 1\n",
            "values of type 'int' where 'float' is expected are planned for TyPy 0.5",
        ),
        (
            "def f(value: float) -> float:\n    return value\nprint(f(2))\n",
            "values of type 'int' where 'float' is expected are planned for TyPy 0.5",
        ),
        (
            "def f() -> float:\n    return 1\n",
            "values of type 'int' where 'float' is expected are planned for TyPy 0.5",
        ),
        (
            "print(1.5 + 1.5)\n",
            "the operator + on 'float' values is planned for TyPy 0.5",
        ),
        (
            "print(1.5 < 2.5)\n",
            "the operator < on 'float' values is planned for TyPy 0.5",
        ),
        (
            "print(float('1.5'))\n",
            "calls of float() with these arguments are planned for TyPy 0.5",
        ),
        (
            "if 1.5:\n    pass\n",
            "the truth of 'float' values is planned for TyPy 0.5",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &shipped()),
            ("TY7000".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
    assert_eq!(refusal("print(1.5 + 'a')\n", &shipped()).0, "TY2002");
}
