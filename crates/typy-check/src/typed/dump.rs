//! The text form of the typed tree: one node a line, indented two spaces a level, its
//! kind and fields, then its type after ` : `, naming classes and methods, never
//! addresses, so it is the same on every run (NFR-11).

use std::fmt::Write as _;

use super::{Callee, Constant, Expr, ExprKind, Fill, Stmt, TypedModule};

/// Returns the text of `module`.
pub(super) fn dump(module: &TypedModule) -> String {
    let mut out = String::new();
    for statement in &module.body {
        match statement {
            Stmt::Expr(expression) => {
                out.push_str("Expr\n");
                expr(module, expression, 1, &mut out);
            }
        }
    }
    out
}

/// Writes `expression` and the nodes inside it, `depth` levels in.
fn expr(module: &TypedModule, expression: &Expr, depth: usize, out: &mut String) {
    let types = &module.types;
    let indent = "  ".repeat(depth);
    let ty = types.display(expression.ty);
    match &expression.kind {
        ExprKind::Constant(Constant::Int(value)) => {
            let _ = writeln!(out, "{indent}Constant {value} : {ty}");
        }
        ExprKind::BinaryOp {
            method,
            reflected,
            left,
            right,
        } => {
            let class = types.class(method.class).name();
            let reflected = if *reflected { " reflected" } else { "" };
            let _ = writeln!(
                out,
                "{indent}BinaryOp builtins.{class}.{} overload {}{reflected} : {ty}",
                method.name, method.overload
            );
            expr(module, left, depth + 1, out);
            expr(module, right, depth + 1, out);
        }
        ExprKind::Call {
            callee: Callee::Builtin { name, overload },
            arguments,
            fills,
        } => {
            let _ = writeln!(
                out,
                "{indent}Call builtins.{name} overload {overload} : {ty}"
            );
            for argument in arguments {
                expr(module, argument, depth + 1, out);
            }
            let fills: Vec<String> = fills.iter().map(fill).collect();
            let _ = writeln!(out, "{indent}  fills {}", fills.join(", "));
        }
    }
}

/// Returns what fills a parameter, as the text form writes it: an argument's index, a
/// list of them for `*args`, or `default`.
fn fill(fill: &Fill) -> String {
    match fill {
        Fill::Argument(index) => index.to_string(),
        Fill::Arguments(indexes) => {
            let indexes: Vec<String> = indexes.iter().map(ToString::to_string).collect();
            format!("[{}]", indexes.join(" "))
        }
        Fill::Default => "default".to_owned(),
    }
}
