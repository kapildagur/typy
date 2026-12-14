use crate::builtins::Builtins;
use crate::tests::check;

/// Returns the built-ins TyPy ships.
fn shipped() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

#[test]
fn true_false_and_none_are_constants_of_their_classes() {
    assert_eq!(
        check("print(True, False, None)\n", &shipped()),
        Ok("Expr\n  \
            Call builtins.print overload 0 : None\n    \
            Constant True : bool\n    \
            Constant False : bool\n    \
            Constant None : None\n    \
            fills [0 1 2], default, default\n"
            .to_owned())
    );
}

#[test]
fn a_bool_where_an_int_or_a_float_is_expected_is_accepted_and_keeps_its_class() {
    for text in [
        "count: int = True\n",
        "count = 1\ncount = True\n",
        "def f(value: int) -> int:\n    return value\nprint(f(True))\n",
        "def f() -> int:\n    return True\n",
        "x: float = False\n",
        "x = True if 2 else 3\ny = 3 if 2 else False\nz = True and 1\n",
        "print(int(True), float(True), abs(True), min(True, 2))\nfor i in range(True):\n    pass\n",
    ] {
        assert!(check(text, &shipped()).is_ok(), "{text:?}");
    }
}

#[test]
fn a_bool_given_to_a_stub_without_bool_is_no_widening() {
    let builtins = crate::tests::stub("class int: ...\ndef take(value: int) -> None: ...\n");
    assert!(check("take(1)\n", &builtins).is_ok());
}
