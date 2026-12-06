use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// A stub whose `int` has `**` and `-x`, another class `**`, with functions that give
/// each type, `None` among them.
fn powers() -> Builtins {
    stub(
        "class int:\n    \
             def __pow__(self, value: int, /) -> int: ...\n    \
             def __neg__(self) -> int: ...\n\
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
