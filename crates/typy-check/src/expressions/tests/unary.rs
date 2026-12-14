use super::shipped;
use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// A stub whose `int` has a negation and an inversion, a `__pos__` of the wrong arity, a
/// subclass with a negation of its own, and one with an inversion a later release plans
/// and a `__pos__` it plans of the wrong arity, with functions that give each type.
fn signs() -> Builtins {
    stub(
        "class int:\n    \
             def __neg__(self) -> int: ...\n    \
             def __pos__(self, value: int, /) -> int: ...\n    \
             def __invert__(self) -> int: ...\n\
         class bool(int): ...\n\
         class small(int):\n    \
             def __neg__(self) -> small: ...\n\
         class wide(int):\n    \
             @planned(\"0.6\")\n    \
             def __invert__(self) -> wide: ...\n    \
             @planned(\"0.6\")\n    \
             def __pos__(self, value: int, /) -> wide: ...\n\
         def broad() -> wide: ...\n\
         def one() -> int: ...\n\
         def yes() -> bool: ...\n\
         def tiny() -> small: ...\n\
         def maybe() -> int | None: ...\n\
         def nothing() -> None: ...\n",
    )
}

/// Returns the line of the typed tree that holds the operator of `text`.
fn operator(text: &str) -> String {
    let dump = check(text, &signs()).expect("accepted");
    dump.lines()
        .find(|line| line.trim_start().starts_with("UnaryOp"))
        .expect("an operator")
        .trim()
        .to_owned()
}

#[test]
fn a_unary_operator_calls_the_method_of_its_operand_s_class() {
    assert_eq!(
        operator("-one()\n"),
        "UnaryOp builtins.int.__neg__ overload 0 : int"
    );
    assert_eq!(
        operator("~one()\n"),
        "UnaryOp builtins.int.__invert__ overload 0 : int"
    );
    assert_eq!(
        operator("-tiny()\n"),
        "UnaryOp builtins.small.__neg__ overload 0 : small"
    );
    assert_eq!(
        operator("~tiny()\n"),
        "UnaryOp builtins.int.__invert__ overload 0 : int"
    );
    let dump = check("-(-one())\n", &signs()).expect("accepted");
    assert_eq!(
        dump,
        "Expr\n  \
         UnaryOp builtins.int.__neg__ overload 0 : int\n    \
         UnaryOp builtins.int.__neg__ overload 0 : int\n      \
         Call builtins.one overload 0 : int\n        \
         fills \n"
    );
}

#[test]
fn an_operand_no_method_takes_is_refused_with_cpython_s_message() {
    for (text, message) in [
        ("+one()\n", "bad operand type for unary +: 'int'"),
        ("-nothing()\n", "bad operand type for unary -: 'NoneType'"),
        ("~maybe()\n", "bad operand type for unary ~: 'int | None'"),
    ] {
        assert_eq!(
            refusal(text, &signs()),
            ("TY2002".to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_bool_operand_is_the_int_it_derives_from_but_for_invert() {
    let dump = check("-yes()\n", &signs()).expect("accepted");
    assert!(
        dump.contains("UnaryOp builtins.int.__neg__ overload 0 : int"),
        "{dump}"
    );
    assert_eq!(
        refusal("print(~True)\n", &shipped()),
        (
            "TY2002".to_owned(),
            "bad operand type for unary ~: 'bool'".to_owned()
        )
    );
}

#[test]
fn not_is_the_other_bool_than_its_operand_s_truth() {
    let dump = check("not 7\nnot True\n", &shipped()).expect("accepted");
    assert!(
        dump.contains(
            "Expr\n  Not : bool\n    Truth builtins.int.__bool__ overload 0 : bool\n      \
             Constant 7 : int\n"
        ),
        "{dump}"
    );
    assert!(
        dump.contains("Expr\n  Not : bool\n    Constant True : bool\n"),
        "{dump}"
    );
    assert_eq!(refusal("not x\n", &shipped()).0, "TY2004");
}

#[test]
fn a_refused_operand_is_reported_alone() {
    assert_eq!(
        refusal("-total\n", &signs()),
        (
            "TY2004".to_owned(),
            "name 'total' is not defined".to_owned()
        )
    );
}

#[test]
fn a_planned_method_hides_its_base_s_and_is_refused_as_planned() {
    assert_eq!(
        refusal("~broad()\n", &signs()),
        (
            "TY7000".to_owned(),
            "the operator ~ on 'wide' values is planned for TyPy 0.6".to_owned()
        )
    );
    // The planned `__pos__` takes an argument, so the operand alone is CPython's error.
    assert_eq!(
        refusal("+broad()\n", &signs()).1,
        "bad operand type for unary +: 'wide'"
    );
    assert_eq!(
        operator("-broad()\n"),
        "UnaryOp builtins.int.__neg__ overload 0 : int"
    );
}
