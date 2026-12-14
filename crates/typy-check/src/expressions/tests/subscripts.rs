//! Subscripts: the `__getitem__` the value's class finds, through the operators' lookup,
//! its overload taking the index; a planned one, and CPython's errors.

use super::shipped;
use crate::tests::{check, refusal, stub};

#[test]
fn a_subscript_calls_the_getitem_of_the_value_s_class_with_the_index() {
    let dump = check("word = 'ab'\nprint(word[-1])\n", &shipped()).expect("accepted");
    assert!(
        dump.contains(
            "BinaryOp builtins.str.__getitem__ overload 0 : str\n      \
             Global word : str\n      \
             UnaryOp builtins.int.__neg__ overload 0 : int\n"
        ),
        "{dump}"
    );
}

#[test]
fn a_subclass_finds_the_getitem_of_the_class_it_derives_from() {
    let builtins = stub(
        "class int: ...\n\
         class str:\n    \
             def __getitem__(self, key: int, /) -> str: ...\n\
         class text(str): ...\n\
         def make() -> text: ...\n",
    );
    let dump = check("first = make()[0]\n", &builtins);
    assert!(
        dump.as_ref()
            .is_ok_and(|dump| dump.contains("BinaryOp builtins.str.__getitem__ overload 0 : str")),
        "{dump:?}"
    );
}

#[test]
fn a_subscript_cpython_refuses_is_its_type_error_and_a_planned_one_planned() {
    let planned = stub(
        "class int: ...\n\
         class str:\n    \
             @planned(\"0.6\")\n    \
             def __getitem__(self, key: str, /) -> str: ...\n\
         def make() -> str: ...\n",
    );
    for (text, builtins, code, message) in [
        (
            "print('ab'['x'])\n",
            shipped(),
            "TY2002",
            "string indices must be integers, not 'str'",
        ),
        (
            "print(nothing[0])\n",
            shipped(),
            "TY2004",
            "name 'nothing' is not defined",
        ),
        (
            "print('ab'[nothing])\n",
            shipped(),
            "TY2004",
            "name 'nothing' is not defined",
        ),
        (
            "print((5)[0])\n",
            shipped(),
            "TY2002",
            "'int' object is not subscriptable",
        ),
        (
            "print('abc'[0:2])\n",
            shipped(),
            "TY7000",
            "slices are planned for TyPy 0.6",
        ),
        (
            "first = make()['x']\n",
            planned,
            "TY7000",
            "the operator [] on 'str' values is planned for TyPy 0.6",
        ),
    ] {
        assert_eq!(
            refusal(text, &builtins),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_bool_indexes_a_str_as_the_int_it_derives_from() {
    let dump = check("print('ab'[True])\n", &shipped()).expect("accepted");
    assert!(
        dump.contains("BinaryOp builtins.str.__getitem__ overload 0 : str"),
        "{dump}"
    );
}
