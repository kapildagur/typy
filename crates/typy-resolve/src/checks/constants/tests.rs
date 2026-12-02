use std::sync::Arc;

use typy_lexer::{Span, Text, decode_number};
use typy_parser::ast::{
    self, ConstantValue, ExprBinOp, ExprConstant, ExprContext, ExprName, ExprUnaryOp, Operator,
    Unaryop,
};

use super::{Key, Value, fold};

const AT: Span = Span::new(0, 1);

/// Returns a constant expression of `value`.
fn constant(value: ConstantValue) -> ast::Expr {
    ast::Expr::Constant(Arc::new(ExprConstant {
        value,
        kind: None,
        span: AT,
    }))
}

/// Returns the number a literal's text reads as, as a constant.
fn number(text: &str) -> ast::Expr {
    constant(ConstantValue::Number(decode_number(text, 0).into_parts().0))
}

fn text(value: &str) -> ast::Expr {
    constant(ConstantValue::Text(Text::from(value)))
}

fn name() -> ast::Expr {
    ast::Expr::Name(Arc::new(ExprName {
        id: "x".to_owned(),
        ctx: ExprContext::Load,
        span: AT,
    }))
}

fn unary(op: Unaryop, operand: ast::Expr) -> ast::Expr {
    ast::Expr::UnaryOp(Arc::new(ExprUnaryOp {
        op,
        operand: Box::new(operand),
        span: AT,
    }))
}

fn binary(left: ast::Expr, op: Operator, right: ast::Expr) -> ast::Expr {
    ast::Expr::BinOp(Arc::new(ExprBinOp {
        left: Box::new(left),
        op,
        right: Box::new(right),
        span: AT,
    }))
}

/// Returns what `expression` folds to, as Python's `repr` writes it, or `None`.
fn folded(expression: &ast::Expr) -> Option<String> {
    fold(expression).and_then(Value::repr)
}

#[test]
fn a_sign_folds_on_a_constant_number_and_on_nothing_else() {
    assert_eq!(
        folded(&unary(Unaryop::USub, number("5"))),
        Some("-5".to_owned())
    );
    assert_eq!(
        folded(&unary(Unaryop::USub, number("0"))),
        Some("0".to_owned())
    );
    assert_eq!(
        folded(&unary(Unaryop::UAdd, number("5"))),
        Some("5".to_owned())
    );
    assert_eq!(
        folded(&unary(Unaryop::USub, number("1.5"))),
        Some("-1.5".to_owned())
    );
    assert_eq!(
        folded(&unary(Unaryop::USub, number("2j"))),
        Some("(-0-2j)".to_owned())
    );
    for unfolded in [
        unary(Unaryop::Not, number("5")),
        unary(Unaryop::Invert, number("5")),
        unary(Unaryop::USub, name()),
        unary(Unaryop::USub, text("s")),
        unary(Unaryop::UAdd, text("s")),
    ] {
        assert_eq!(folded(&unfolded), None, "{unfolded:?}");
    }
}

#[test]
fn a_sum_folds_from_a_real_left_side_and_a_complex_right_side_only() {
    let sum = binary(number("1"), Operator::Add, number("2j"));
    assert_eq!(folded(&sum), Some("(1+2j)".to_owned()));
    let difference = binary(
        unary(Unaryop::USub, number("1.5")),
        Operator::Sub,
        number("2j"),
    );
    assert_eq!(folded(&difference), Some("(-1.5-2j)".to_owned()));
    let negative_int = binary(
        unary(Unaryop::USub, number("1")),
        Operator::Add,
        number("2j"),
    );
    assert_eq!(folded(&negative_int), Some("(-1+2j)".to_owned()));
    for unfolded in [
        binary(number("1"), Operator::Mult, number("2j")),
        binary(number("1"), Operator::Add, name()),
        binary(name(), Operator::Add, number("2j")),
        binary(number("1j"), Operator::Add, number("2j")),
        binary(text("s"), Operator::Add, number("2j")),
        binary(number("1"), Operator::Add, number("2")),
    ] {
        assert_eq!(folded(&unfolded), None, "{unfolded:?}");
    }
}

#[test]
fn singletons_are_written_and_keyed_as_python_writes_and_compares_them() {
    for (value, written) in [
        (Value::None, "None"),
        (Value::True, "True"),
        (Value::False, "False"),
        (Value::Ellipsis, "Ellipsis"),
    ] {
        assert_eq!(value.repr().as_deref(), Some(written));
    }
    assert_eq!(
        folded(&constant(ConstantValue::Ellipsis)).as_deref(),
        Some("Ellipsis")
    );
    assert_eq!(Value::Ellipsis.key(), Key::Ellipsis);
    assert_eq!(Value::None.key(), Key::None);
    assert_eq!(Value::True.key(), Key::Int(false, vec![1]));
    assert_eq!(Value::False.key(), Key::Int(false, Vec::new()));
}
