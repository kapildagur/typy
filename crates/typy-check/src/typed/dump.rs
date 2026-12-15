//! The text form of the typed tree: one node a line, indented two spaces a level, its
//! kind and fields, then its type after ` : `, naming classes, methods, functions and
//! variables, never addresses, so it is the same on every run (NFR-11).

use std::fmt::Write as _;

use typy_types::TypeTable;

use super::{
    Callee, Constant, Expr, ExprKind, Fill, Function, Link, MethodRef, Stmt, Target, TypedModule,
    Variable,
};

/// The names an expression's reads and targets name: the module's, and the locals of the
/// function they stand in, if any.
struct Names<'tree> {
    module: &'tree TypedModule,
    locals: &'tree [Variable],
}

impl Names<'_> {
    /// Returns the name of the variable `target`.
    fn of(&self, target: Target) -> &str {
        match target {
            Target::Global(index) => &self.module.variables[index].name,
            Target::Local(index) => &self.locals[index].name,
        }
    }
}

/// Returns the text of `module`: a line for each module variable, then each function with
/// its parameters, locals and statements, then the module's statements.
pub(super) fn dump(module: &TypedModule) -> String {
    let mut out = String::new();
    for variable in &module.variables {
        let ty = module.types.display(variable.ty);
        let _ = writeln!(out, "Variable {} : {ty}", variable.name);
    }
    for function in &module.functions {
        function_text(module, function, &mut out);
    }
    let names = Names {
        module,
        locals: &[],
    };
    for statement in &module.body {
        stmt(&names, statement, 0, &mut out);
    }
    out
}

/// Writes `function`: its header, a line for each local, its parameters first, then its
/// statements, one level in.
fn function_text(module: &TypedModule, function: &Function, out: &mut String) {
    let returns = module.types.display(function.returns);
    let _ = writeln!(out, "Function {} -> {returns}", function.name);
    for (index, local) in function.locals.iter().enumerate() {
        let kind = if index < function.parameters {
            "Parameter"
        } else {
            "Local"
        };
        let ty = module.types.display(local.ty);
        let default = if function.default(index).is_some() {
            " with a default"
        } else {
            ""
        };
        let _ = writeln!(out, "  {kind} {} : {ty}{default}", local.name);
    }
    let names = Names {
        module,
        locals: &function.locals,
    };
    for statement in &function.body {
        stmt(&names, statement, 1, out);
    }
}

/// Writes `statement` and its expressions, `depth` levels in.
fn stmt(names: &Names<'_>, statement: &Stmt, depth: usize, out: &mut String) {
    let indent = "  ".repeat(depth);
    match statement {
        Stmt::Expr(expression) => {
            let _ = writeln!(out, "{indent}Expr");
            expr(names, expression, depth + 1, out);
        }
        Stmt::Assign { targets, value } => {
            let targets: Vec<&str> = targets.iter().map(|&target| names.of(target)).collect();
            let _ = writeln!(out, "{indent}Assign {}", targets.join(", "));
            expr(names, value, depth + 1, out);
        }
        Stmt::Return(value) => {
            let _ = writeln!(out, "{indent}Return");
            if let Some(value) = value {
                expr(names, value, depth + 1, out);
            }
        }
        Stmt::While { test, body, orelse } => {
            let _ = writeln!(out, "{indent}While");
            expr(names, test, depth + 1, out);
            clauses(names, ("Do", body), orelse, depth, out);
        }
        Stmt::ForRange {
            target,
            start,
            stop,
            step,
            body,
            orelse,
            ..
        } => {
            let _ = writeln!(out, "{indent}ForRange {}", names.of(*target));
            for (part, value) in [
                ("Start", start.as_deref()),
                ("Stop", Some(&**stop)),
                ("Step", step.as_deref()),
            ] {
                if let Some(value) = value {
                    let _ = writeln!(out, "{indent}  {part}");
                    expr(names, value, depth + 2, out);
                }
            }
            clauses(names, ("Do", body), orelse, depth, out);
        }
        Stmt::Break => {
            let _ = writeln!(out, "{indent}Break");
        }
        Stmt::Continue => {
            let _ = writeln!(out, "{indent}Continue");
        }
        Stmt::If { test, body, orelse } => {
            let _ = writeln!(out, "{indent}If");
            expr(names, test, depth + 1, out);
            clauses(names, ("Then", body), orelse, depth, out);
        }
    }
}

/// Writes the clauses of a compound statement `depth` levels in: the statements `body`
/// under their word, such as `Do`, then those of `orelse` under `Else`, when it has any.
fn clauses(
    names: &Names<'_>,
    (word, body): (&str, &[Stmt]),
    orelse: &[Stmt],
    depth: usize,
    out: &mut String,
) {
    let indent = "  ".repeat(depth);
    let _ = writeln!(out, "{indent}  {word}");
    for statement in body {
        stmt(names, statement, depth + 2, out);
    }
    if !orelse.is_empty() {
        let _ = writeln!(out, "{indent}  Else");
        for statement in orelse {
            stmt(names, statement, depth + 2, out);
        }
    }
}

/// Writes `expression` and the nodes inside it, `depth` levels in.
/// Returns `constant` as the dump writes it: an `int` in decimal, a `float` as Rust
/// writes a double, a `str` by its `repr()`, and `True`, `False` and `None`.
fn constant_text(constant: &Constant) -> String {
    match constant {
        Constant::Int(value) => value.to_string(),
        Constant::Bool(true) => "True".to_owned(),
        Constant::Bool(false) => "False".to_owned(),
        Constant::Float(value) => format!("{value:?}"),
        Constant::Str(text) => text.repr(),
        Constant::None => "None".to_owned(),
    }
}

fn expr(names: &Names<'_>, expression: &Expr, depth: usize, out: &mut String) {
    let module = names.module;
    let types = &module.types;
    let indent = "  ".repeat(depth);
    let ty = types.display(expression.ty);
    match &expression.kind {
        ExprKind::Constant(constant) => {
            let _ = writeln!(out, "{indent}Constant {} : {ty}", constant_text(constant));
        }
        ExprKind::Global(index) => {
            let name = names.of(Target::Global(*index));
            let _ = writeln!(out, "{indent}Global {name} : {ty}");
        }
        ExprKind::Local(index) => {
            let name = names.of(Target::Local(*index));
            let _ = writeln!(out, "{indent}Local {name} : {ty}");
        }
        ExprKind::BinaryOp {
            method,
            reflected,
            left,
            right,
        } => {
            let method = qualified(types, method);
            let reflected = if *reflected { " reflected" } else { "" };
            let _ = writeln!(out, "{indent}BinaryOp {method}{reflected} : {ty}");
            expr(names, left, depth + 1, out);
            expr(names, right, depth + 1, out);
        }
        ExprKind::Chain { operands, links } => {
            let links: Vec<String> = links
                .iter()
                .map(|link| match link {
                    Link::Method(method, reflected) => {
                        let reflected = if *reflected { " reflected" } else { "" };
                        format!("{}{reflected}", qualified(types, method))
                    }
                    Link::Identity { negated: false } => "is".to_owned(),
                    Link::Identity { negated: true } => "is not".to_owned(),
                })
                .collect();
            let _ = writeln!(out, "{indent}Chain {} : {ty}", links.join(", "));
            for operand in operands {
                expr(names, operand, depth + 1, out);
            }
        }
        ExprKind::UnaryOp { method, operand } => {
            let _ = writeln!(out, "{indent}UnaryOp {} : {ty}", qualified(types, method));
            expr(names, operand, depth + 1, out);
        }
        ExprKind::BoolOp { and, values, truth } => {
            let word = if *and { "And" } else { "Or" };
            let test = truth.as_ref().map_or_else(String::new, |method| {
                format!(" by {}", qualified(types, method))
            });
            let _ = writeln!(out, "{indent}{word}{test} : {ty}");
            for value in values {
                expr(names, value, depth + 1, out);
            }
        }
        ExprKind::IfExp { test, body, orelse } => {
            let _ = writeln!(out, "{indent}IfExp : {ty}");
            for part in [test, body, orelse] {
                expr(names, part, depth + 1, out);
            }
        }
        ExprKind::Not(operand) => {
            let _ = writeln!(out, "{indent}Not : {ty}");
            expr(names, operand, depth + 1, out);
        }
        ExprKind::Truth { method, operand } => {
            let _ = writeln!(out, "{indent}Truth {} : {ty}", qualified(types, method));
            expr(names, operand, depth + 1, out);
        }
        ExprKind::Call {
            callee,
            arguments,
            fills,
        } => {
            let callee = match callee {
                Callee::Builtin { name, overload } => {
                    format!("builtins.{name} overload {overload}")
                }
                Callee::Function(index) => module.functions[*index].name.clone(),
                Callee::New(method) => qualified(types, method),
            };
            let _ = writeln!(out, "{indent}Call {callee} : {ty}");
            for argument in arguments {
                expr(names, argument, depth + 1, out);
            }
            let fills: Vec<String> = fills.iter().map(fill).collect();
            let _ = writeln!(out, "{indent}  fills {}", fills.join(", "));
        }
    }
}

/// Returns `method` as the text form writes it, such as `builtins.int.__add__ overload 0`.
fn qualified(types: &TypeTable, method: &MethodRef) -> String {
    format!(
        "builtins.{}.{} overload {}",
        types.class(method.class).name(),
        method.name,
        method.overload
    )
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
