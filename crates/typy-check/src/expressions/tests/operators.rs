use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// A stub with an overloaded method, a subclass that defines a reflected method anew,
/// one that plans a method its base has, a method of the wrong arity, methods a later
/// release plans on `int` and on `str`, and functions that give each type.
fn numbers() -> Builtins {
    stub(
        "class int:\n    \
             @overload\n    \
             def __add__(self, value: int, /) -> int: ...\n    \
             @overload\n    \
             def __add__(self, value: float, /) -> float: ...\n    \
             def __sub__(self) -> int: ...\n    \
             @planned(\"0.5\")\n    \
             def __truediv__(self, value: int, /) -> float: ...\n    \
             @planned(\"0.5\")\n    \
             def __mod__(self, value: int, /) -> int: ...\n    \
             @planned(\"0.5\")\n    \
             def __lshift__(self, value: int, /) -> int: ...\n    \
             @planned(\"0.5\")\n    \
             def __rshift__(self, value: int, /) -> int: ...\n    \
             @planned(\"0.5\")\n    \
             def __floordiv__(self, value: int, /) -> int: ...\n\
         class bool(int):\n    \
             def __radd__(self, value: int, /) -> bool: ...\n\
         class small(int):\n    \
             @planned(\"0.6\")\n    \
             def __add__(self, value: int, /) -> small: ...\n\
         class float:\n    \
             def __rmul__(self, value: float, /) -> float: ...\n\
         class str:\n    \
             @planned(\"0.5\")\n    \
             def __add__(self, value: str, /) -> str: ...\n    \
             @planned(\"0.5\")\n    \
             def __rmul__(self, value: int, /) -> str: ...\n    \
             @planned(\"0.7\")\n    \
             def __mod__(self, value: object, /) -> str: ...\n\
         def one() -> int: ...\n\
         def text() -> str: ...\n\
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
    // A `bool` given to `int`'s method is planned, so it is not written `1`.
    assert_eq!(
        refusal("yes() + 1\n", &numbers()),
        (
            "TY7000".to_owned(),
            "arithmetic on bool values is planned for TyPy 0.5".to_owned()
        )
    );
    assert_eq!(
        operator("one() + tiny()\n"),
        "BinaryOp builtins.int.__add__ overload 0 : int"
    );
}

#[test]
fn operands_no_method_takes_are_refused_with_cpython_s_message() {
    let cases = [
        // `int` declares `__sub__`, which takes no operand.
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
            "unsupported operand type(s) for +: 'NoneType' and 'NoneType'",
        ),
        (
            "1 @ 1\n",
            "unsupported operand type(s) for @: 'int' and 'int'",
        ),
        // CPython's `str` has no `__sub__`, and `None` no `__truediv__`; the planned
        // `int.__truediv__` takes no `None`, and `str.__add__` no `int`.
        (
            "text() - text()\n",
            "unsupported operand type(s) for -: 'str' and 'str'",
        ),
        (
            "nothing() / nothing()\n",
            "unsupported operand type(s) for /: 'NoneType' and 'NoneType'",
        ),
        (
            "maybe() / 1\n",
            "unsupported operand type(s) for /: 'int | None' and 'int'",
        ),
        (
            "1 / nothing()\n",
            "unsupported operand type(s) for /: 'int' and 'NoneType'",
        ),
        (
            "text() + 1\n",
            "unsupported operand type(s) for +: 'str' and 'int'",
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
fn an_operator_that_reaches_a_method_a_later_release_plans_is_planned() {
    for symbol in ["/", "%", "<<", ">>", "//"] {
        assert_eq!(
            refusal(&format!("1 {symbol} 1\n"), &numbers()),
            (
                "TY7000".to_owned(),
                format!("the operator {symbol} on 'int' values is planned for TyPy 0.5")
            ),
            "{symbol}"
        );
    }
    let cases = [
        (
            "text() + text()\n",
            "the operator + on 'str' values is planned for TyPy 0.5",
        ),
        // `int.__mul__` does not take a `str`, and `str.__rmul__` is planned.
        (
            "2 * text()\n",
            "the operator * on 'str' values is planned for TyPy 0.5",
        ),
        (
            "text() % 1\n",
            "the operator % on 'str' values is planned for TyPy 0.7",
        ),
        // `small` plans an `__add__` of its own, which hides the one of `int`.
        (
            "tiny() + 1\n",
            "the operator + on 'small' values is planned for TyPy 0.6",
        ),
        // `bool` finds the method of `int`, the class it derives from.
        (
            "yes() // 1\n",
            "the operator // on 'bool' values is planned for TyPy 0.5",
        ),
    ];
    for (text, message) in cases {
        assert_eq!(
            refusal(text, &numbers()),
            ("TY7000".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}
