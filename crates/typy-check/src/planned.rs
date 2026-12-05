//! The features the checker does not take yet, each with the release that plans it, which
//! a program that uses one is refused with: one code for all, `TY7000` (DIA-12).

use typy_diagnostics::{Code, Diagnostic};

use typy_lexer::{Number, Span};
use typy_parser::ast::{ConstantValue, Expr, Operator, Stmt};

/// Returns the refusal of the statement `statement`, whose kind the checker does not take
/// yet: the checker takes expression statements and assignments itself.
pub(crate) fn statement(statement: &Stmt) -> Diagnostic {
    let (feature, release) = match statement {
        Stmt::FunctionDef(_) => ("function definitions are", "0.5"),
        Stmt::Return(_) => ("return statements are", "0.5"),
        Stmt::For(_) => ("for loops are", "0.5"),
        Stmt::While(_) => ("while loops are", "0.5"),
        Stmt::If(_) => ("if statements are", "0.5"),
        Stmt::Pass(_) | Stmt::Break(_) | Stmt::Continue(_) => {
            ("pass, break and continue are", "0.5")
        }
        Stmt::ClassDef(_) => ("classes are", "0.6"),
        Stmt::Delete(_) => ("del statements are", "0.7"),
        Stmt::With(_) => ("with statements are", "0.7"),
        Stmt::Raise(_) => ("raise statements are", "0.7"),
        Stmt::Try(_) | Stmt::TryStar(_) => ("try statements are", "0.7"),
        Stmt::Assert(_) => ("assert statements are", "0.7"),
        Stmt::Import(_) | Stmt::ImportFrom(_) => ("imports are", "0.7"),
        Stmt::Global(_) => ("global declarations are", "0.7"),
        Stmt::TypeAlias(_) => ("type statements are", "0.8"),
        Stmt::Match(_) => ("match statements are", "0.9"),
        Stmt::Nonlocal(_) => ("nonlocal declarations are", "0.9"),
        // Expression statements and assignments, which the checker takes, never come here.
        _ => ("async functions, loops and with statements are", "0.12"),
    };
    planned(feature, release, statement.span())
}

/// Returns the refusal of the expression `expression`, whose kind the checker does not
/// take yet: the checker takes integer constants, binary operators, calls and names
/// itself.
pub(crate) fn expression(expression: &Expr) -> Diagnostic {
    let (feature, release) = match expression {
        Expr::Constant(constant) if matches!(constant.value, ConstantValue::Bytes(_)) => {
            ("bytes are", "0.6")
        }
        Expr::Constant(constant) if constant.value == ConstantValue::Ellipsis => {
            ("the ellipsis is", "0.11")
        }
        Expr::Constant(constant)
            if matches!(constant.value, ConstantValue::Number(Number::Imaginary(_))) =>
        {
            ("imaginary numbers are", "0.11")
        }
        Expr::BoolOp(_) => ("'and' and 'or' are", "0.5"),
        Expr::UnaryOp(_) => ("unary operators are", "0.5"),
        Expr::IfExp(_) => ("conditional expressions are", "0.5"),
        Expr::Compare(_) => ("comparisons are", "0.5"),
        // A slice stands only in a subscript, which is refused whole.
        Expr::Subscript(_) | Expr::Slice(_) => ("subscripts are", "0.5"),
        Expr::Dict(_) | Expr::Set(_) | Expr::List(_) | Expr::Tuple(_) => {
            ("lists, tuples, dicts and sets are", "0.6")
        }
        Expr::ListComp(_) | Expr::SetComp(_) | Expr::DictComp(_) => ("comprehensions are", "0.6"),
        Expr::JoinedStr(_) | Expr::FormattedValue(_) => ("f-strings are", "0.6"),
        Expr::Attribute(_) => ("attributes are", "0.6"),
        Expr::Starred(_) => ("unpacking with * is", "0.6"),
        Expr::NamedExpr(_) => ("assignment expressions are", "0.9"),
        Expr::Lambda(_) => ("lambdas are", "0.9"),
        Expr::GeneratorExp(_) => ("generator expressions are", "0.9"),
        Expr::Yield(_) | Expr::YieldFrom(_) => ("yield is", "0.9"),
        Expr::TemplateStr(_) | Expr::Interpolation(_) => ("t-strings are", "0.11"),
        Expr::Await(_) => ("await is", "0.12"),
        // Integer constants, binary operators, calls and names, which the checker takes,
        // never come here.
        _ => ("float, bool, str and None constants are", "0.5"),
    };
    planned(feature, release, expression.span())
}

/// The binary operators whose methods the built-ins do not declare yet, with the release
/// that plans them. `+` is declared, and `@`, which no built-in class defines, is a type
/// error, as in CPython, when its operands' classes do not define it.
const OPERATORS: [(Operator, &str); 11] = [
    (Operator::Sub, "0.5"),
    (Operator::Mult, "0.5"),
    (Operator::Div, "0.5"),
    (Operator::Mod, "0.5"),
    (Operator::Pow, "0.5"),
    (Operator::LShift, "0.5"),
    (Operator::RShift, "0.5"),
    (Operator::BitOr, "0.5"),
    (Operator::BitXor, "0.5"),
    (Operator::BitAnd, "0.5"),
    (Operator::FloorDiv, "0.5"),
];

/// Returns the refusal of the binary operator `operator`, written `symbol`, at `span`,
/// when a later release plans the methods it calls, or `None` when none does.
pub(crate) fn operator(operator: Operator, symbol: &str, span: Span) -> Option<Diagnostic> {
    OPERATORS
        .iter()
        .find(|(planned, _)| *planned == operator)
        .map(|&(_, release)| planned(&format!("the operator {symbol} is"), release, span))
}

/// The classes of Python's built-ins that the built-ins' stub does not declare yet, with
/// the release that plans them.
const CLASSES: [(&str, &str); 10] = [
    ("float", "0.5"),
    ("bool", "0.5"),
    ("complex", "0.5"),
    ("bytes", "0.6"),
    ("bytearray", "0.6"),
    ("list", "0.6"),
    ("tuple", "0.6"),
    ("dict", "0.6"),
    ("set", "0.6"),
    ("frozenset", "0.6"),
];

/// Returns the refusal of `part`, the part of an annotation that names no type TyPy
/// knows: a class of Python's built-ins a later release plans, alone or with type
/// arguments, is planned, and any other name is undefined (`TY2009`).
pub(crate) fn annotation(part: &Expr) -> Diagnostic {
    let name = match part {
        Expr::Subscript(subscript) => subscript.value.as_ref(),
        other => other,
    };
    let span = part.span();
    let Expr::Name(name) = name else {
        return Diagnostic::error(
            Code::UNKNOWN_TYPE,
            "this annotation names no type",
            span.start()..span.end(),
        );
    };
    match CLASSES.iter().find(|(class, _)| *class == name.id) {
        Some(&(class, release)) => planned(&format!("values of type '{class}' are"), release, span),
        None => Diagnostic::error(
            Code::UNKNOWN_TYPE,
            format!("name '{}' is not defined", name.id),
            span.start()..span.end(),
        ),
    }
}

/// Returns the refusal of a feature planned for `release`, at `span`.
pub(crate) fn planned(feature: &str, release: &str, span: Span) -> Diagnostic {
    Diagnostic::error(
        Code::PLANNED,
        format!("{feature} planned for TyPy {release}"),
        span.start()..span.end(),
    )
}
