use crate::builtins::Builtins;
use crate::tests::{check, refusal};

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
fn a_bool_where_an_int_is_expected_is_planned_and_where_a_bool_is_accepted() {
    let cases = [
        "count: int = True\n",
        "count = 1\ncount = True\n",
        "def f(value: int) -> int:\n    return value\nprint(f(True))\n",
        "def f() -> int:\n    return True\n",
        "print(True + 1)\n",
        "print(1 + True)\n",
    ];
    for text in cases {
        let (code, message) = refusal(text, &shipped());
        assert_eq!(code, "TY7000", "{text:?}");
        assert!(
            message.ends_with("planned for TyPy 0.5")
                && (message.starts_with("values of type 'bool' where 'int' is expected")
                    || message.starts_with("arithmetic on bool values")),
            "{text:?}: {message}"
        );
    }
    let accepted = "def f(flag: bool) -> bool:\n    return flag\nflag: bool = f(True)\n";
    assert!(check(accepted, &shipped()).is_ok());
}

#[test]
fn a_bool_given_to_a_stub_without_bool_is_no_widening() {
    let builtins = crate::tests::stub("class int: ...\ndef take(value: int) -> None: ...\n");
    assert!(check("take(1)\n", &builtins).is_ok());
}
