use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};

use crate::builtins::Builtins;
use crate::program::check_module;
use crate::typed::{Callee, Constant, ExprKind, Fill, Stmt};

#[test]
fn a_typed_module_gives_its_statements_their_types_and_places() {
    let text = "print(7)\n";
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let builtins = Builtins::load().expect("the shipped stub");
    let module = check_module(parsed.module(), &builtins).expect("accepted");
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
