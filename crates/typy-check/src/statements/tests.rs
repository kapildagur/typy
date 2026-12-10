mod branches;
mod iteration;
mod loops;

use crate::builtins::Builtins;
use crate::tests::{check, refusal, stub};

/// Returns the built-ins TyPy ships.
pub(super) fn builtins() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

#[test]
fn an_assignment_binds_a_module_variable_its_reads_name() {
    assert_eq!(
        check("total = 1 + 2\nprint(total)\n", &builtins()),
        Ok("Variable total : int\n\
            Assign total\n  \
            BinaryOp builtins.int.__add__ overload 0 : int\n    \
            Constant 1 : int\n    \
            Constant 2 : int\n\
            Expr\n  \
            Call builtins.print overload 0 : None\n    \
            Global total : int\n    \
            fills [0], default, default\n"
            .to_owned())
    );
}

#[test]
fn chained_annotated_and_augmented_assignments_bind_in_order() {
    let dump = check(
        "a = b = 1\nc: int = a\nc += b\nd: int\nd = 2\nnothing = print()\n",
        &builtins(),
    )
    .expect("accepted");
    assert_eq!(
        dump,
        "Variable a : int\n\
         Variable b : int\n\
         Variable c : int\n\
         Variable d : int\n\
         Variable nothing : None\n\
         Assign a, b\n  \
         Constant 1 : int\n\
         Assign c\n  \
         Global a : int\n\
         Assign c\n  \
         BinaryOp builtins.int.__add__ overload 0 : int\n    \
         Global c : int\n    \
         Global b : int\n\
         Assign d\n  \
         Constant 2 : int\n\
         Assign nothing\n  \
         Call builtins.print overload 0 : None\n    \
         fills [], default, default\n"
    );
}

#[test]
fn a_value_of_another_type_or_an_annotation_after_the_first_binding_is_refused() {
    let cases = [
        (
            "total = 1\ntotal = print()\n",
            "'total' is an int here, and is assigned None",
        ),
        (
            "total: int = print()\n",
            "'total' is an int here, and is assigned None",
        ),
        (
            "total = print()\ntotal += 1\n",
            "unsupported operand type(s) for +: 'NoneType' and 'int'",
        ),
        (
            "total = 1\ntotal: int = 2\n",
            "'total' is annotated after its type is fixed",
        ),
        (
            "total: int\ntotal: int\n",
            "'total' is annotated after its type is fixed",
        ),
    ];
    for (text, message) in cases {
        let (_, found) = refusal(text, &builtins());
        assert_eq!(found, message, "{text:?}");
    }
    let (code, _) = refusal("total = 1\ntotal = print()\n", &builtins());
    assert_eq!(code, "TY2005");
}

#[test]
fn a_read_before_the_module_assigns_the_variable_is_refused() {
    for text in [
        "print(total)\ntotal = 1\n",
        "total: int\nprint(total)\n",
        "total += 1\n",
    ] {
        assert_eq!(
            refusal(text, &builtins()),
            (
                "TY2007".to_owned(),
                "name 'total' is not defined".to_owned()
            ),
            "{text:?}"
        );
    }
}

#[test]
fn a_variable_the_module_binds_hides_the_built_in_of_its_name() {
    assert_eq!(
        refusal("print = 1\nprint(2)\n", &builtins()),
        (
            "TY2002".to_owned(),
            "'int' object is not callable".to_owned()
        )
    );
}

#[test]
fn an_annotation_of_a_planned_or_unknown_type_is_refused_and_silences_the_variable() {
    let cases = [
        (
            "total: float = 1\nprint(total)\n",
            "TY7000",
            "values of type 'int' where 'float' is expected are planned for TyPy 0.5",
        ),
        (
            "total: int = True\nprint(total)\n",
            "TY7000",
            "values of type 'bool' where 'int' is expected are planned for TyPy 0.5",
        ),
        (
            "items: list[int]\n",
            "TY7000",
            "values of type 'list' are planned for TyPy 0.6",
        ),
        (
            "total: amount = 1\nprint(total)\n",
            "TY2009",
            "name 'amount' is not defined",
        ),
        ("total: 3 = 1\n", "TY2009", "this annotation names no type"),
        (
            "total: object = 1\n",
            "TY7000",
            "variables of type 'object' are planned for TyPy 0.11",
        ),
        (
            "total: int | None = 1\n",
            "TY7000",
            "variables of type 'int | None' are planned for TyPy 0.5",
        ),
    ];
    for (text, code, message) in cases {
        assert_eq!(
            refusal(text, &builtins()),
            (code.to_owned(), message.to_owned()),
            "{text:?}"
        );
    }
}

#[test]
fn a_target_a_later_release_plans_is_refused() {
    let cases = [
        (
            "a, b = 1\n",
            "lists, tuples, dicts and sets are planned for TyPy 0.6",
        ),
        ("a.b = 1\n", "attributes are planned for TyPy 0.6"),
        ("a.b: int = 1\n", "attributes are planned for TyPy 0.6"),
        ("a.b += 1\n", "attributes are planned for TyPy 0.6"),
        (
            "total = print\n",
            "functions as values are planned for TyPy 0.9",
        ),
    ];
    for (text, message) in cases {
        let refusals = check(text, &builtins()).expect_err("refused");
        assert_eq!(refusals[0].1, message, "{text:?}");
    }
}

#[test]
fn a_type_is_named_with_its_article_in_the_refusal() {
    let builtins = stub("class int: ...\nclass str: ...\ndef text() -> str: ...\n");
    assert_eq!(
        refusal("total = 1\ntotal = text()\n", &builtins),
        (
            "TY2005".to_owned(),
            "'total' is an int here, and is assigned a str".to_owned()
        )
    );
}

#[test]
fn an_annotated_value_refused_is_reported_once() {
    assert_eq!(
        refusal("total: int = missing\nprint(total)\n", &builtins()),
        (
            "TY2004".to_owned(),
            "name 'missing' is not defined".to_owned()
        )
    );
}

#[test]
fn an_augmented_assignment_whose_result_has_another_type_is_refused() {
    let builtins = stub(
        "class str: ...\n\
         class int:\n    \
             def __add__(self, value: int, /) -> str: ...\n",
    );
    assert_eq!(
        refusal("total = 1\ntotal += 1\n", &builtins),
        (
            "TY2005".to_owned(),
            "'total' is an int here, and is assigned a str".to_owned()
        )
    );
}

#[test]
fn pass_does_nothing_and_leaves_no_statement() {
    assert_eq!(
        check("def f() -> None:\n    pass\n\npass\n", &builtins()),
        Ok("Function f -> None\n".to_owned())
    );
}

#[test]
fn a_str_constant_is_a_str_variables_and_functions_hold() {
    assert_eq!(
        check(
            "def greet(name: str) -> str:\n    return name\nword = greet('caf\\xe9 \"x\"')\n",
            &builtins()
        ),
        Ok("Variable word : str\n\
            Function greet -> str\n  \
              Parameter name : str\n  \
              Return\n    \
                Local name : str\n\
            Assign word\n  \
              Call greet : str\n    \
                Constant 'caf\u{e9} \"x\"' : str\n    \
                fills 0\n"
            .to_owned())
    );
}

#[test]
fn a_str_constant_may_hold_a_lone_surrogate() {
    let dump = check("text = 'a\\ud800'\n", &builtins()).expect("accepted");
    assert!(dump.contains("Constant 'a\\ud800' : str"), "{dump}");
}
