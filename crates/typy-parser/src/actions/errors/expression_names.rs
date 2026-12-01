//! CPython's word for each kind of expression in its errors: `_PyPegen_get_expr_name`.

use crate::ast;

/// Returns CPython's word for an expression in its errors, such as `function call`.
pub(crate) fn expression_name(expression: &ast::Expr) -> &'static str {
    use ast::Expr as E;
    match expression {
        E::Attribute(_) => "attribute",
        E::Subscript(_) => "subscript",
        E::Starred(_) => "starred",
        E::Name(_) => "name",
        E::List(_) => "list",
        E::Tuple(_) => "tuple",
        E::Lambda(_) => "lambda",
        E::Call(_) => "function call",
        E::BoolOp(_) | E::BinOp(_) | E::UnaryOp(_) => "expression",
        E::GeneratorExp(_) => "generator expression",
        E::Yield(_) | E::YieldFrom(_) => "yield expression",
        E::Await(_) => "await expression",
        E::ListComp(_) => "list comprehension",
        E::SetComp(_) => "set comprehension",
        E::DictComp(_) => "dict comprehension",
        E::Dict(_) => "dict literal",
        E::Set(_) => "set display",
        E::JoinedStr(_) | E::FormattedValue(_) => "f-string expression",
        E::TemplateStr(_) | E::Interpolation(_) => "t-string expression",
        E::Constant(constant) => match constant.value {
            ast::ConstantValue::None => "None",
            ast::ConstantValue::False => "False",
            ast::ConstantValue::True => "True",
            ast::ConstantValue::Ellipsis => "ellipsis",
            _ => "literal",
        },
        E::Compare(_) => "comparison",
        E::IfExp(_) => "conditional expression",
        E::NamedExpr(_) => "named expression",
        // A slice is only ever the index of a subscript, which no error names, so CPython's
        // function has no case for it.
        E::Slice(_) => "slice",
    }
}
