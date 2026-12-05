use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// A stub with an overloaded method, a subclass that defines a reflected method anew,
/// one that does not, a method of the wrong arity, and functions that give each type.
fn numbers() -> Builtins {
    stub(
        "class int:\n    \
             @overload\n    \
             def __add__(self, value: int, /) -> int: ...\n    \
             @overload\n    \
             def __add__(self, value: float, /) -> float: ...\n    \
             def __sub__(self) -> int: ...\n\
         class bool(int):\n    \
             def __radd__(self, value: int, /) -> bool: ...\n\
         class small(int): ...\n\
         class float:\n    \
             def __rmul__(self, value: float, /) -> float: ...\n\
         def one() -> int: ...\n\
         def yes() -> bool: ...\n\
         def tiny() -> small: ...\n\
         def real() -> float: ...\n\
         def maybe() -> int | None: ...\n\
         def nothing() -> None: ...\n",
    )
}

/// Returns the line of the typed tree that holds the operator of `text`.
fn operator(text: &str) -> String {
    let dump = check(text, &numbers()).expect("accepted");
    dump.lines()
        .find(|line| line.trim_start().starts_with("BinaryOp"))
        .expect("an operator")
        .trim()
        .to_owned()
}

#[test]
fn the_left_operand_s_method_takes_the_first_overload_that_takes_the_right() {
    assert_eq!(
        operator("one() + 1\n"),
        "BinaryOp builtins.int.__add__ overload 0 : int"
    );
    assert_eq!(
        operator("one() + real()\n"),
        "BinaryOp builtins.int.__add__ overload 1 : float"
    );
    let dump = check("one() + real()\n", &numbers()).expect("accepted");
    assert!(dump.contains("Call builtins.real overload 0 : float"));
}

#[test]
fn the_right_operand_s_reflected_method_is_tried_when_the_left_has_none() {
    assert_eq!(
        operator("one() * real()\n"),
        "BinaryOp builtins.float.__rmul__ overload 0 reflected : float"
    );
}

#[test]
fn a_subclass_that_defines_the_reflected_method_anew_is_tried_first() {
    assert_eq!(
        operator("1 + yes()\n"),
        "BinaryOp builtins.bool.__radd__ overload 0 reflected : bool"
    );
    assert_eq!(
        operator("yes() + 1\n"),
        "BinaryOp builtins.int.__add__ overload 0 : int"
    );
    assert_eq!(
        operator("one() + tiny()\n"),
        "BinaryOp builtins.int.__add__ overload 0 : int"
    );
}

#[test]
fn operands_no_method_takes_are_refused_with_cpython_s_message() {
    let cases = [
        (
            "one() - 1\n",
            "unsupported operand type(s) for -: 'int' and 'int'",
        ),
        (
            "maybe() + 1\n",
            "unsupported operand type(s) for +: 'int | None' and 'int'",
        ),
        (
            "nothing() + nothing()\n",
            "unsupported operand type(s) for +: 'None' and 'None'",
        ),
        (
            "1 @ 1\n",
            "unsupported operand type(s) for @: 'int' and 'int'",
        ),
        (
            "1 / 1\n",
            "unsupported operand type(s) for /: 'int' and 'int'",
        ),
        (
            "1 % 1\n",
            "unsupported operand type(s) for %: 'int' and 'int'",
        ),
        (
            "1 ** 1\n",
            "unsupported operand type(s) for **: 'int' and 'int'",
        ),
        (
            "1 << 1\n",
            "unsupported operand type(s) for <<: 'int' and 'int'",
        ),
        (
            "1 >> 1\n",
            "unsupported operand type(s) for >>: 'int' and 'int'",
        ),
        (
            "1 | 1\n",
            "unsupported operand type(s) for |: 'int' and 'int'",
        ),
        (
            "1 ^ 1\n",
            "unsupported operand type(s) for ^: 'int' and 'int'",
        ),
        (
            "1 & 1\n",
            "unsupported operand type(s) for &: 'int' and 'int'",
        ),
        (
            "1 // 1\n",
            "unsupported operand type(s) for //: 'int' and 'int'",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &numbers()),
            ("TY2002".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn an_operand_refused_is_reported_once_and_both_operands_are_checked() {
    let refusals = check("x + y\n", &numbers()).expect_err("refused");
    let codes: Vec<&str> = refusals.iter().map(|(code, _, _)| code.as_str()).collect();
    assert_eq!(codes, ["TY2004", "TY2004"]);
    assert_eq!(refusal("1 + x\n", &numbers()).0, "TY2004");
}
