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
fn an_int_where_a_float_is_expected_and_float_powers_are_planned() {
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
            "print(1.5 ** 2.5)\n",
            "the operator ** on 'float' values is planned for TyPy 0.5",
        ),
        (
            "print(min(1, 2.5))\n",
            "values of type 'int' where 'float' is expected are planned for TyPy 0.5",
        ),
        (
            "print(float('1.5'))\n",
            "calls of float() with these arguments are planned for TyPy 0.5",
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
    // An argument no overload takes is the `TypeError`, not the widening of another.
    assert_eq!(refusal("print(min(1, None))\n", &shipped()).0, "TY2001");
}

#[test]
fn float_arithmetic_comparisons_truth_and_min_take_floats() {
    let text = "x = 1.5\nprint(x + 2.5, x - 1.0, x * x, x / 0.5, x < 2.0 <= x, -x == x)\n\
                print(x != 0.5, min(x, 0.5), max(1.0, x, 3.0), x == 'a', x // 2.0, x % 0.5)\nif x:\n    print(x)\n";
    let dump = check(text, &shipped()).expect("accepted");
    for part in [
        "BinaryOp builtins.float.__add__ overload 0 : float",
        "BinaryOp builtins.float.__truediv__ overload 0 : float",
        "BinaryOp builtins.float.__floordiv__ overload 0 : float",
        "BinaryOp builtins.float.__mod__ overload 0 : float",
        "Chain builtins.float.__lt__ overload 0, builtins.float.__le__ overload 0 : bool",
        "BinaryOp builtins.float.__eq__ overload 0 : bool",
        "BinaryOp builtins.str.__eq__ overload 0 reflected : bool",
        "Call builtins.min overload 2 : float",
        "Truth builtins.float.__bool__ overload 0 : bool",
    ] {
        assert!(dump.contains(part), "{part}{dump}");
    }
}

#[test]
fn an_int_operand_reaches_a_float_method_or_its_reflected_one() {
    let text = "n = 3\nprint(1.5 + n, n - 1.5, n * 0.5, n / 2.5, n < 2.5, 2.5 == n)\n\
                print(n // 1.5, n % 2.5, 1.5 // n)\n";
    let dump = check(text, &shipped()).expect("accepted");
    for part in [
        "BinaryOp builtins.float.__add__ overload 0 : float\n      Constant 1.5 : float\n      \
         Global n : int\n",
        "BinaryOp builtins.float.__rsub__ overload 0 reflected : float\n",
        "BinaryOp builtins.float.__rmul__ overload 0 reflected : float\n",
        "BinaryOp builtins.float.__rtruediv__ overload 0 reflected : float\n",
        "BinaryOp builtins.float.__gt__ overload 0 reflected : bool\n",
        "BinaryOp builtins.float.__rfloordiv__ overload 0 reflected : float\n",
        "BinaryOp builtins.float.__rmod__ overload 0 reflected : float\n",
        "BinaryOp builtins.float.__floordiv__ overload 0 : float\n",
        "BinaryOp builtins.float.__eq__ overload 0 : bool\n",
    ] {
        assert!(dump.contains(part), "{part}{dump}");
    }
}
