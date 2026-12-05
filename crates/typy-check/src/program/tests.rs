use crate::builtins::Builtins;
use crate::tests::{check, refusal};

/// Returns the built-ins TyPy ships.
fn shipped() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

#[test]
fn the_program_of_the_first_slice_checks_to_its_typed_tree() {
    assert_eq!(
        check("print(1 + 2)\n", &shipped()),
        Ok("Expr\n  \
            Call builtins.print overload 0 : None\n    \
            BinaryOp builtins.int.__add__ overload 0 : int\n      \
            Constant 1 : int\n      \
            Constant 2 : int\n    \
            fills [0], default, default\n"
            .to_owned())
    );
    assert_eq!(check("", &shipped()), Ok(String::new()));
}

/// Each statement the checker does not take yet, and the start of its refusal.
const PLANNED_STATEMENTS: [(&str, &str); 23] = [
    (
        "def f(): pass\n",
        "function definitions are planned for TyPy 0.5",
    ),
    ("return\n", "return statements are planned for TyPy 0.5"),
    ("x = 1\n", "assignments are planned for TyPy 0.5"),
    ("x += 1\n", "assignments are planned for TyPy 0.5"),
    ("x: int\n", "assignments are planned for TyPy 0.5"),
    ("for x in y: pass\n", "for loops are planned for TyPy 0.5"),
    ("while x: pass\n", "while loops are planned for TyPy 0.5"),
    ("if x: pass\n", "if statements are planned for TyPy 0.5"),
    (
        "pass\n",
        "pass, break and continue are planned for TyPy 0.5",
    ),
    ("class C: pass\n", "classes are planned for TyPy 0.6"),
    ("del x\n", "del statements are planned for TyPy 0.7"),
    ("with x: pass\n", "with statements are planned for TyPy 0.7"),
    ("raise x\n", "raise statements are planned for TyPy 0.7"),
    (
        "try:\n    pass\nfinally:\n    pass\n",
        "try statements are planned for TyPy 0.7",
    ),
    ("assert x\n", "assert statements are planned for TyPy 0.7"),
    ("import os\n", "imports are planned for TyPy 0.7"),
    ("from os import path\n", "imports are planned for TyPy 0.7"),
    ("global x\n", "global declarations are planned for TyPy 0.7"),
    ("type T = int\n", "type statements are planned for TyPy 0.8"),
    (
        "match x:\n    case _: pass\n",
        "match statements are planned for TyPy 0.9",
    ),
    (
        "nonlocal x\n",
        "nonlocal declarations are planned for TyPy 0.9",
    ),
    (
        "async def f(): pass\n",
        "async functions, loops and with statements are planned for TyPy 0.12",
    ),
    (
        "try:\n    pass\nexcept* E:\n    pass\n",
        "try statements are planned for TyPy 0.7",
    ),
];

/// Each expression the checker does not take yet, and its refusal.
const PLANNED_EXPRESSIONS: [(&str, &str); 29] = [
    (
        "1.5\n",
        "float, bool, str and None constants are planned for TyPy 0.5",
    ),
    (
        "'text'\n",
        "float, bool, str and None constants are planned for TyPy 0.5",
    ),
    (
        "None\n",
        "float, bool, str and None constants are planned for TyPy 0.5",
    ),
    ("b'x'\n", "bytes are planned for TyPy 0.6"),
    ("...\n", "the ellipsis is planned for TyPy 0.11"),
    ("2j\n", "imaginary numbers are planned for TyPy 0.11"),
    ("1 and 2\n", "'and' and 'or' are planned for TyPy 0.5"),
    ("-1\n", "unary operators are planned for TyPy 0.5"),
    (
        "1 if 2 else 3\n",
        "conditional expressions are planned for TyPy 0.5",
    ),
    ("1 < 2\n", "comparisons are planned for TyPy 0.5"),
    ("x[0]\n", "subscripts are planned for TyPy 0.5"),
    (
        "[1]\n",
        "lists, tuples, dicts and sets are planned for TyPy 0.6",
    ),
    (
        "(1, 2)\n",
        "lists, tuples, dicts and sets are planned for TyPy 0.6",
    ),
    (
        "[y for y in z]\n",
        "comprehensions are planned for TyPy 0.6",
    ),
    ("f'{x}'\n", "f-strings are planned for TyPy 0.6"),
    ("x.y\n", "attributes are planned for TyPy 0.6"),
    ("print(*x)\n", "unpacking with * is planned for TyPy 0.6"),
    (
        "(x := 1)\n",
        "assignment expressions are planned for TyPy 0.9",
    ),
    ("lambda: 1\n", "lambdas are planned for TyPy 0.9"),
    (
        "(y for y in z)\n",
        "generator expressions are planned for TyPy 0.9",
    ),
    ("t'{x}'\n", "t-strings are planned for TyPy 0.11"),
    (
        "{1}\n",
        "lists, tuples, dicts and sets are planned for TyPy 0.6",
    ),
    (
        "{1: 2}\n",
        "lists, tuples, dicts and sets are planned for TyPy 0.6",
    ),
    (
        "{y: y for y in z}\n",
        "comprehensions are planned for TyPy 0.6",
    ),
    ("print(**x)\n", "unpacking with ** is planned for TyPy 0.9"),
    (
        "True\n",
        "float, bool, str and None constants are planned for TyPy 0.5",
    ),
    (
        "{y for y in z}\n",
        "comprehensions are planned for TyPy 0.6",
    ),
    ("await x\n", "await is planned for TyPy 0.12"),
    ("yield x\n", "yield is planned for TyPy 0.9"),
];

#[test]
fn each_feature_a_later_step_or_release_plans_is_refused_with_its_release() {
    for (text, message) in PLANNED_STATEMENTS.iter().chain(&PLANNED_EXPRESSIONS) {
        assert_eq!(
            refusal(text, &shipped()),
            ("TY7000".to_owned(), (*message).to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn every_error_is_reported_in_the_order_of_the_source() {
    let refusals = check("x\nprint(y + 1)\npass\n", &shipped()).expect_err("refused");
    let found: Vec<(&str, std::ops::Range<u32>)> = refusals
        .iter()
        .map(|(code, _, span)| (code.as_str(), span.clone()))
        .collect();
    assert_eq!(
        found,
        [("TY2004", 0..1), ("TY2004", 8..9), ("TY7000", 15..19)]
    );
}
