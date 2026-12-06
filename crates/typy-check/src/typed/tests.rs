use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};

use typy_resolve::resolve_module;

use crate::builtins::Builtins;
use crate::program::check_module;
use crate::typed::{Callee, Constant, ExprKind, Fill, Stmt};

#[test]
fn a_typed_module_gives_its_statements_their_types_and_places() {
    let text = "print(7)\n";
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let builtins = Builtins::load().expect("the shipped stub");
    let table = resolve_module(parsed.module(), &source).expect("names CPython resolves");
    let module = check_module(parsed.module(), &table, &builtins).expect("accepted");
    let [Stmt::Expr(call)] = module.body() else {
        panic!("one expression statement");
    };
    assert_eq!(call.span(), 0..8);
    assert_eq!(module.types().display(call.ty()), "None");
    let ExprKind::Call {
        callee,
        arguments,
        fills,
    } = call.kind()
    else {
        panic!("a call");
    };
    assert_eq!(
        callee,
        &Callee::Builtin {
            name: "print".to_owned(),
            overload: 0
        }
    );
    assert_eq!(
        fills,
        &[Fill::Arguments(vec![0]), Fill::Default, Fill::Default]
    );
    assert_eq!(
        arguments[0].kind(),
        &ExprKind::Constant(Constant::Int(7.into()))
    );
    assert_eq!(arguments[0].span(), 6..7);
}

#[test]
fn a_typed_module_names_its_variables_in_the_order_of_their_first_binding() {
    let text = "total = 1\nnothing = print()\n";
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let builtins = Builtins::load().expect("the shipped stub");
    let table = resolve_module(parsed.module(), &source).expect("names CPython resolves");
    let module = check_module(parsed.module(), &table, &builtins).expect("accepted");
    let variables: Vec<(&str, String)> = module
        .variables()
        .iter()
        .map(|variable| (variable.name(), module.types().display(variable.ty())))
        .collect();
    assert_eq!(
        variables,
        [("total", "int".to_owned()), ("nothing", "None".to_owned())]
    );
}

#[test]
fn a_typed_module_gives_each_function_its_parameters_locals_result_and_body() {
    let text =
        "def add(left: int, right: int) -> int:\n    total = left + right\n    return total\n";
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let builtins = Builtins::load().expect("the shipped stub");
    let table = resolve_module(parsed.module(), &source).expect("names CPython resolves");
    let module = check_module(parsed.module(), &table, &builtins).expect("accepted");
    let [function] = module.functions() else {
        panic!("one function");
    };
    let names = |variables: &[crate::typed::Variable]| -> Vec<String> {
        variables
            .iter()
            .map(|variable| variable.name().to_owned())
            .collect()
    };
    assert_eq!(function.name(), "add");
    assert_eq!(names(function.parameters()), ["left", "right"]);
    assert_eq!(names(function.locals()), ["left", "right", "total"]);
    assert_eq!(module.types().display(function.returns()), "int");
    assert!(matches!(
        function.body(),
        [Stmt::Assign { .. }, Stmt::Return(Some(_))]
    ));
}
