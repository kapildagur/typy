use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// A stub whose `int` has `==`, `<` and `>`, a subclass that defines none anew, a class
/// with `>` alone, `str` with `==` and `<` a later release plans, and functions that
/// give each type.
fn orders() -> Builtins {
    stub(
        "class int:\n    \
             def __eq__(self, value: int, /) -> bool: ...\n    \
             def __lt__(self, value: int, /) -> bool: ...\n    \
             def __gt__(self, value: int, /) -> bool: ...\n\
         class bool(int): ...\n\
         class small(int): ...\n\
         class gap:\n    \
             def __gt__(self, value: gap, /) -> bool: ...\n\
         class str:\n    \
             @planned(\"0.5\")\n    \
             def __eq__(self, value: object, /) -> bool: ...\n    \
             @planned(\"0.5\")\n    \
             def __lt__(self, value: str, /) -> bool: ...\n\
         def one() -> int: ...\n\
         def yes() -> bool: ...\n\
         def tiny() -> small: ...\n\
         def hole() -> gap: ...\n\
         def text() -> str: ...\n\
         def maybe() -> int | None: ...\n\
         def nothing() -> None: ...\n",
    )
}

/// Returns the line of the typed tree that holds the comparison of `text`.
fn comparison(text: &str) -> String {
    let dump = check(text, &orders()).expect("accepted");
    dump.lines()
        .find(|line| line.trim_start().starts_with("BinaryOp"))
        .expect("a comparison")
        .trim()
        .to_owned()
}

#[test]
fn a_comparison_calls_the_left_operand_s_method_and_gives_its_type() {
    assert_eq!(
        comparison("one() < 1\n"),
        "BinaryOp builtins.int.__lt__ overload 0 : bool"
    );
    assert_eq!(
        comparison("one() == 1\n"),
        "BinaryOp builtins.int.__eq__ overload 0 : bool"
    );
}

#[test]
fn the_reflected_method_is_tried_for_operands_of_one_class_too() {
    assert_eq!(
        comparison("hole() < hole()\n"),
        "BinaryOp builtins.gap.__gt__ overload 0 reflected : bool"
    );
}

#[test]
fn a_subclass_s_reflected_method_is_tried_first_though_it_does_not_define_it_anew() {
    assert_eq!(
        comparison("one() < tiny()\n"),
        "BinaryOp builtins.int.__gt__ overload 0 reflected : bool"
    );
    assert_eq!(
        comparison("tiny() < one()\n"),
        "BinaryOp builtins.int.__lt__ overload 0 : bool"
    );
}

#[test]
fn comparisons_no_method_takes_are_refused_as_cpython_refuses_or_runs_them() {
    let cases = [
        (
            "one() < nothing()\n",
            "TY2002",
            "'<' not supported between instances of 'int' and 'NoneType'",
        ),
        (
            "nothing() >= nothing()\n",
            "TY2002",
            "'>=' not supported between instances of 'NoneType' and 'NoneType'",
        ),
        (
            "maybe() <= 1\n",
            "TY2002",
            "'<=' not supported between instances of 'int | None' and 'int'",
        ),
        // CPython compares the identity of operands no method takes.
        (
            "one() == nothing()\n",
            "TY7000",
            "comparing 'int' and 'NoneType' with == is planned for TyPy 0.11",
        ),
        (
            "nothing() != nothing()\n",
            "TY7000",
            "comparing 'NoneType' and 'NoneType' with != is planned for TyPy 0.11",
        ),
        // A union finds no method yet, nor `object`'s identity.
        (
            "maybe() == 1\n",
            "TY7000",
            "comparing 'int | None' and 'int' with == is planned for TyPy 0.6",
        ),
        (
            "text() < text()\n",
            "TY7000",
            "the operator < on 'str' values is planned for TyPy 0.5",
        ),
        (
            "text() == 1\n",
            "TY7000",
            "the operator == on 'str' values is planned for TyPy 0.5",
        ),
        // The planned `str.__lt__` takes no `int`, as CPython's does not.
        (
            "text() < 1\n",
            "TY2002",
            "'<' not supported between instances of 'str' and 'int'",
        ),
    ];
    for (text, code, message) in cases {
        assert_eq!(
            refusal(text, &orders()),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn identity_is_a_chain_of_any_two_operands_and_membership_is_planned() {
    for (text, part) in [
        ("one() is None\n", "Chain is : bool\n"),
        ("one() is not None\n", "Chain is not : bool\n"),
        (
            "one() < 2 is not None\n",
            "Chain builtins.int.__lt__ overload 0, is not : bool\n",
        ),
    ] {
        let dump = check(text, &orders()).expect("accepted");
        assert!(dump.contains(part), "{text:?}: {dump}");
    }
    for text in ["1 in one()\n", "1 not in one()\n", "1 < 2 in one()\n"] {
        assert_eq!(
            refusal(text, &orders()),
            (
                "TY7000".to_owned(),
                "'in' and 'not in' are planned for TyPy 0.6".to_owned()
            ),
            "{text:?}"
        );
    }
    assert_eq!(refusal("1 < x < 3\n", &orders()).0, "TY2004");
    assert_eq!(refusal("x < 1\n", &orders()).0, "TY2004");
}

#[test]
fn a_chain_compares_each_pair_of_neighbours_and_gives_the_last_comparison_s_type() {
    let dump = check("one() < 2 == 2 > tiny()\n", &orders()).expect("accepted");
    assert!(
        dump.contains(
            "Expr\n  Chain builtins.int.__lt__ overload 0, builtins.int.__eq__ overload 0, \
             builtins.int.__lt__ overload 0 reflected : bool\n    \
             Call builtins.one overload 0 : int\n"
        ),
        "{dump}"
    );
    assert_eq!(
        refusal("1 < 2 < nothing()\n", &orders()),
        (
            "TY2002".to_owned(),
            "'<' not supported between instances of 'int' and 'NoneType'".to_owned()
        )
    );
}

#[test]
fn equality_no_method_of_the_operands_takes_compares_their_identity_through_object() {
    let shipped = Builtins::load().expect("the shipped stub");
    let declared = "def x() -> float:\n    return 1.5\n";
    for (comparison, method) in [
        ("x() == None", "__eq__"),
        ("None != x()", "__ne__"),
        ("None == None", "__eq__"),
        ("1 != None", "__ne__"),
    ] {
        let dump = check(&format!("{declared}print({comparison})\n"), &shipped).expect("accepted");
        assert!(
            dump.contains(&format!("BinaryOp builtins.object.{method} overload 0")),
            "{comparison}: {dump}"
        );
    }
    // `str` takes a value of any class itself, and an ordering finds no fallback.
    let dump = check("print('a' == 1)\n", &shipped).expect("accepted");
    assert!(
        dump.contains("BinaryOp builtins.str.__eq__ overload 0 : bool"),
        "{dump}"
    );
    assert_eq!(
        refusal("print(1.5 < None)\n", &shipped),
        (
            "TY2002".to_owned(),
            "'<' not supported between instances of 'float' and 'NoneType'".to_owned()
        )
    );
}

#[test]
fn a_bool_compares_as_the_int_it_derives_from() {
    assert_eq!(
        comparison("yes() > 1\n"),
        "BinaryOp builtins.int.__gt__ overload 0 : bool"
    );
}
