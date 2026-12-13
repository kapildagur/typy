use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// A stub whose `int` has `**`, `-x` and `+x`, another class `**`, with functions that give
/// each type, `None` among them.
fn powers() -> Builtins {
    stub(
        "class int:\n    \
             def __pow__(self, value: int, /) -> int: ...\n    \
             def __neg__(self) -> int: ...\n    \
             def __pos__(self) -> int: ...\n\
         class gap:\n    \
             def __pow__(self, value: gap, /) -> gap: ...\n\
         def one() -> int: ...\n\
         def hole() -> gap: ...\n\
         def nothing() -> None: ...\n",
    )
}

#[test]
fn an_int_to_a_non_negative_integer_literal_is_an_int() {
    for text in ["one() ** 2\n", "one() ** 0\n", "2 ** (100)\n"] {
        let dump = check(text, &powers()).expect("accepted");
        assert!(
            dump.contains("BinaryOp builtins.int.__pow__ overload 0 : int"),
            "{text:?}: {dump}"
        );
    }
}

#[test]
fn an_int_to_any_other_exponent_is_planned_until_it_may_be_a_float() {
    for text in ["one() ** one()\n", "2 ** -1\n"] {
        assert_eq!(
            refusal(text, &powers()),
            (
                "TY7000".to_owned(),
                "int ** int with an exponent other than a non-negative integer literal is \
                 planned for TyPy 0.11"
                    .to_owned()
            ),
            "{text:?}"
        );
    }
}

#[test]
fn another_class_s_power_takes_any_exponent_its_method_takes() {
    let dump = check("hole() ** hole()\n", &powers()).expect("accepted");
    assert!(dump.contains("BinaryOp builtins.gap.__pow__ overload 0 : gap"));
}

#[test]
fn operands_no_power_takes_are_named_as_cpython_names_them() {
    assert_eq!(
        refusal("nothing() ** 2\n", &powers()),
        (
            "TY2002".to_owned(),
            "unsupported operand type(s) for ** or pow(): 'NoneType' and 'int'".to_owned()
        )
    );
}

/// Returns the built-ins TyPy ships.
fn shipped() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

#[test]
fn a_float_power_whose_result_cannot_be_complex_is_a_float() {
    let declared = "def x() -> float:\n    return 1.5\ndef n() -> int:\n    return 2\n";
    for (power, method) in [
        ("x() ** n()", "__pow__ overload 0"),
        ("x() ** 2", "__pow__ overload 0"),
        ("x() ** -3", "__pow__ overload 0"),
        ("x() ** 2.0", "__pow__ overload 0"),
        ("x() ** -0.0", "__pow__ overload 0"),
        ("x() ** -1e400", "__pow__ overload 0"),
        ("2.5 ** x()", "__pow__ overload 0"),
        ("(+0.0) ** x()", "__pow__ overload 0"),
        ("2 ** x()", "__rpow__ overload 0 reflected"),
        ("(-(-2)) ** x()", "__rpow__ overload 0 reflected"),
        ("n() ** 2.0", "__rpow__ overload 0 reflected"),
        ("-2.0 ** x()", "__pow__ overload 0"),
    ] {
        let text = format!("{declared}print({power})\n");
        let dump = check(&text, &shipped()).expect("accepted");
        assert!(
            dump.contains(&format!("BinaryOp builtins.float.{method} : float")),
            "{power}: {dump}"
        );
    }
}

#[test]
fn a_float_power_that_may_be_complex_is_planned_until_a_value_may_be_either() {
    let declared = "def x() -> float:\n    return 1.5\ndef n() -> int:\n    return 2\n";
    for power in [
        "x() ** 0.5",
        "x() ** x()",
        "x() ** -2.5",
        "(-2.0) ** x()",
        "(-0.0) ** x()",
        "(-2) ** x()",
        "n() ** 0.5",
        "x() ** (1 / 2)",
        "(~2) ** x()",
        "(-x()) ** 0.5",
    ] {
        let text = format!("{declared}print({power})\n");
        assert_eq!(
            refusal(&text, &shipped()),
            (
                "TY7000".to_owned(),
                "float ** float with a base that may be negative and an exponent that may \
                 have a fraction, which may give a complex, is planned for TyPy 0.11"
                    .to_owned()
            ),
            "{power}"
        );
    }
}

#[test]
fn an_int_to_a_signed_literal_is_an_int_when_the_sign_leaves_it_non_negative() {
    let dump = check("x = one() ** +2\ny = one() ** -(-2)\n", &powers()).expect("accepted");
    assert_eq!(
        dump.matches("BinaryOp builtins.int.__pow__ overload 0 : int")
            .count(),
        2,
        "{dump}"
    );
}

#[test]
fn a_constant_that_is_no_number_is_no_whole_exponent() {
    let odd = stub(
        "class str:\n    pass\n\
         class float:\n    \
             def __pow__(self, value: str, /) -> float: ...\n\
         def x() -> float: ...\n",
    );
    assert_eq!(
        refusal("x() ** 'a'\n", &odd).1,
        "float ** float with a base that may be negative and an exponent that may have a \
         fraction, which may give a complex, is planned for TyPy 0.11"
    );
}
