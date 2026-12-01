use typy_lexer::{Number, Span, Text};

use super::{ConstantValue, Expr, ExprConstant, ExprContext, ExprName, ModModule, Stmt, StmtExpr};

#[test]
fn a_tree_holds_its_nodes_and_their_spans() {
    let name = Expr::Name(ExprName {
        id: "x".to_owned(),
        ctx: ExprContext::Load,
        span: Span::new(0, 1),
    });
    let module = ModModule {
        body: vec![Stmt::Expr(StmtExpr {
            value: Box::new(name.clone()),
            span: Span::new(0, 1),
        })],
        type_ignores: Vec::new(),
    };
    let Stmt::Expr(statement) = &module.body[0] else {
        panic!("an expression statement");
    };
    assert_eq!(*statement.value, name);
    assert_eq!(module.clone(), module);
}

#[test]
fn a_constant_holds_each_kind_of_value() {
    let values = [
        ConstantValue::None,
        ConstantValue::True,
        ConstantValue::False,
        ConstantValue::Ellipsis,
        ConstantValue::Number(Number::Float(1.5)),
        ConstantValue::Text(Text::from("a")),
        ConstantValue::Bytes(b"a".to_vec()),
    ];
    for (index, value) in values.iter().enumerate() {
        let constant = ExprConstant {
            value: value.clone(),
            kind: None,
            span: Span::new(0, 1),
        };
        assert_eq!(constant.value, *value);
        assert!(
            values
                .iter()
                .enumerate()
                .all(|(other, value)| (other == index) == (value == &constant.value))
        );
    }
}
