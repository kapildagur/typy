use super::shipped;
use crate::tests::{check, refusal, stub};

#[test]
fn a_call_of_int_is_a_call_of_the_overload_of_its_new_that_takes_the_arguments() {
    for (text, overload, fills) in [
        ("int()\n", 0, "default"),
        ("int(7)\n", 0, "0"),
        ("int('7')\n", 1, "0"),
        ("int('7', base=16)\n", 2, "0, 1"),
        ("int(7.5)\n", 3, "0"),
    ] {
        let dump = check(text, &shipped()).expect("accepted");
        assert!(
            dump.contains(&format!(
                "  Call builtins.int.__new__ overload {overload} : int\n"
            )),
            "{dump}"
        );
        assert!(dump.contains(&format!("    fills {fills}\n")), "{dump}");
    }
}

#[test]
fn a_call_of_str_takes_a_value_of_any_class_by_position_or_by_keyword() {
    for (text, fills) in [
        ("str()\n", "default"),
        ("str(None)\n", "0"),
        ("str(object=True)\n", "0"),
    ] {
        let dump = check(text, &shipped()).expect("accepted");
        assert!(
            dump.contains("  Call builtins.str.__new__ overload 0 : str\n"),
            "{dump}"
        );
        assert!(dump.contains(&format!("    fills {fills}\n")), "{dump}");
    }
    assert_eq!(refusal("str(x=1)\n", &shipped()).0, "TY2006");
}

#[test]
fn a_call_of_bool_is_given_the_truth_of_its_argument() {
    let cases = [
        ("bool()\n", None),
        (
            "bool(7)\n",
            Some("Truth builtins.int.__bool__ overload 0 : bool"),
        ),
        (
            "bool('')\n",
            Some("Truth builtins.str.__len__ overload 0 : bool"),
        ),
        (
            "bool(None)\n",
            Some("Truth builtins.NoneType.__bool__ overload 0 : bool"),
        ),
        ("bool(True)\n", Some("Constant True : bool")),
    ];
    for (text, argument) in cases {
        let dump = check(text, &shipped()).expect("accepted");
        assert!(
            dump.contains("  Call builtins.bool.__new__ overload 0 : bool\n"),
            "{dump}"
        );
        if let Some(argument) = argument {
            assert!(dump.contains(&format!("    {argument}\n")), "{dump}");
        }
    }
}

#[test]
fn bool_of_a_value_whose_class_has_no_truth_is_planned() {
    let builtins = stub(
        "class int:\n    pass\n\
         class bool(int):\n    def __new__(cls, o: object = ..., /) -> bool: ...\n\
         class str:\n    pass\n",
    );
    assert_eq!(
        refusal("def f(s: str) -> bool:\n    return bool(s)\n", &builtins),
        (
            "TY7000".to_owned(),
            "the truth of 'str' values is planned for TyPy 0.11".to_owned()
        )
    );
}

#[test]
fn a_call_only_a_planned_new_takes_is_planned_for_its_release() {
    let builtins = stub(
        "class int:\n    @overload\n    def __new__(cls, x: int = ..., /) -> int: ...\n\
         \x20   @overload\n    @planned(\"0.9\")\n    def __new__(cls, x: str, /) -> int: ...\n\
         class str:\n    pass\n",
    );
    assert_eq!(
        refusal("def f(s: str) -> int:\n    return int(s)\n", &builtins),
        (
            "TY7000".to_owned(),
            "calls of int() with these arguments are planned for TyPy 0.9".to_owned()
        )
    );
}

#[test]
fn arguments_only_a_planned_new_takes_are_planned_and_others_are_refused() {
    let cases = [
        (
            "int(True)\n",
            "TY7000",
            "values of type 'bool' where 'int' is expected are planned for TyPy 0.5",
        ),
        (
            "int(None)\n",
            "TY2001",
            "no overload of int() takes these arguments",
        ),
    ];
    for (text, code, message) in cases {
        assert_eq!(
            refusal(text, &shipped()),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
    assert_eq!(refusal("int(1, 2)\n", &shipped()).0, "TY2001");
    // A refused argument is reported, and the call is not.
    assert_eq!(refusal("int(x)\n", &shipped()).0, "TY2004");
}

#[test]
fn a_call_of_float_takes_an_int_a_float_or_a_str_and_nothing_else() {
    for (text, overload, fills) in [
        ("float(7)\n", 0, "0"),
        ("float()\n", 1, "default"),
        ("float(1.5)\n", 1, "0"),
        ("float('1.5')\n", 2, "0"),
    ] {
        let dump = check(text, &shipped()).expect("accepted");
        assert!(
            dump.contains(&format!(
                "  Call builtins.float.__new__ overload {overload} : float\n"
            )),
            "{text:?}: {dump}"
        );
        assert!(dump.contains(&format!("    fills {fills}\n")), "{dump}");
    }
    assert_eq!(
        refusal("float(None)\n", &shipped()),
        (
            "TY2001".to_owned(),
            "no overload of float() takes these arguments".to_owned()
        )
    );
    assert_eq!(
        refusal("float(True)\n", &shipped()).1,
        "values of type 'bool' where 'int' is expected are planned for TyPy 0.5"
    );
    assert_eq!(refusal("float('1', 2)\n", &shipped()).0, "TY2001");
}
