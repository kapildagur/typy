use crate::builtins::Builtins;
use crate::tests::{check, refusal};

/// Returns the built-ins TyPy ships.
fn shipped() -> Builtins {
    Builtins::load().expect("the shipped stub")
}

#[test]
fn a_module_that_reads_its_name_binds_main_to_it_before_its_first_statement() {
    let typed = check("print(__name__ == \"__main__\")\n", &shipped()).expect("checks");
    assert!(
        typed.starts_with(
            "Variable __name__ : str\nAssign __name__\n  Constant '__main__' : str\nExpr\n"
        ),
        "{typed}"
    );
}

#[test]
fn a_module_that_never_names_its_name_holds_no_such_variable() {
    let typed = check("x = 1\nprint(x)\n", &shipped()).expect("checks");
    assert!(!typed.contains("__name__"), "{typed}");
}

#[test]
fn a_function_called_by_the_first_statement_finds_the_name_bound() {
    let text = "def name() -> str:\n    return __name__\nprint(name())\n";
    let typed = check(text, &shipped()).expect("checks");
    assert!(
        typed.contains("Assign __name__\n  Constant '__main__' : str\n"),
        "{typed}"
    );
    let text = "print(name())\ndef name() -> str:\n    return __name__\n";
    assert_eq!(refusal(text, &shipped()).0, "TY2007");
}

#[test]
fn a_local_of_the_same_name_binds_no_module_variable() {
    let text = "def f() -> None:\n    __name__ = 'f'\n    print(__name__)\nf()\n";
    let typed = check(text, &shipped()).expect("checks");
    assert!(!typed.contains("Variable __name__"), "{typed}");
}

#[test]
fn the_name_is_a_str_the_module_may_bind_again_only_to_a_str() {
    let typed = check("__name__ = 'other'\nprint(__name__)\n", &shipped()).expect("checks");
    assert!(typed.contains("Constant 'other' : str"), "{typed}");
    assert_eq!(
        refusal("__name__ = 1\n", &shipped()),
        (
            "TY2005".to_owned(),
            "'__name__' is a str here, and is assigned an int".to_owned()
        )
    );
}
