//! The type of each expression the checker takes, in the order Python evaluates them
//! (EXP-01): integer, str, bool and None constants, names, subscripts, binary and unary
//! operators, comparisons, `and` and `or`, conditional expressions and calls; the others
//! are refused as planned.

mod boolean;
mod calls;
mod comparisons;
mod conditional;
mod lookup;
mod operators;
mod overloads;
mod power;
mod subscripts;
#[cfg(test)]
mod tests;
mod truth;
mod unary;

use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::Number;
use typy_parser::ast::{self, ConstantValue};
use typy_types::{Type, TypeId};

use crate::planned;
use crate::program::Checker;
use crate::typed::{Constant, Expr, ExprKind, Target};

impl Checker<'_> {
    /// Returns the typed form of `expression`, or nothing when it is refused, with its
    /// diagnostics recorded.
    pub(crate) fn expression(&mut self, expression: &ast::Expr) -> Option<Expr> {
        let span = expression.span();
        match expression {
            ast::Expr::Constant(constant) => {
                let (constant, class) = match &constant.value {
                    ConstantValue::Number(Number::Integer(value)) => {
                        (Constant::Int(value.clone()), "int")
                    }
                    // CPython refuses to write a lone surrogate to standard output, with
                    // `UnicodeEncodeError`, which a str holding one waits for.
                    ConstantValue::Text(text) if text.as_str().is_none() => {
                        let feature = "str constants that hold a lone surrogate are";
                        return self.refuse(planned::planned(feature, "0.5", span));
                    }
                    ConstantValue::Text(text) => (Constant::Str(text.clone()), "str"),
                    ConstantValue::True => (Constant::Bool(true), "bool"),
                    ConstantValue::False => (Constant::Bool(false), "bool"),
                    ConstantValue::None => (Constant::None, "NoneType"),
                    _ => return self.refuse(planned::expression(expression)),
                };
                Some(Expr {
                    kind: ExprKind::Constant(constant),
                    ty: self.instance(class),
                    span: span.start()..span.end(),
                })
            }
            ast::Expr::BinOp(operation) => self.binary(operation),
            ast::Expr::UnaryOp(operation) => self.unary(operation),
            ast::Expr::Compare(comparison) => self.compare(comparison),
            ast::Expr::IfExp(expression) => self.conditional(expression),
            ast::Expr::BoolOp(operation) => self.either(operation),
            ast::Expr::Call(call) => {
                let called = self.call(call)?;
                if self.is_range(called.ty) {
                    return self.refuse(planned::planned("ranges as values are", "0.7", span));
                }
                Some(called)
            }
            ast::Expr::Name(name) => self.name(name),
            ast::Expr::Subscript(subscript) => self.subscript(subscript),
            other => self.refuse(planned::expression(other)),
        }
    }

    /// Returns a read of the variable `name`, which its scope has assigned, or refuses it:
    /// read before it is assigned, a function, built-in or of the module, or a built-in
    /// class, which are values of later releases, or a name nothing binds. A variable
    /// whose binding was refused is not reported again (DIA-07).
    fn name(&mut self, name: &ast::ExprName) -> Option<Expr> {
        let span = name.span;
        if let Some(place) = self.place(&name.id) {
            return self.read(place, span);
        }
        if self.is_local(&name.id) {
            return self.refuse(unassigned(&name.id, true, span));
        }
        if self.defined(&name.id).is_some() || self.builtins.function(&name.id).is_some() {
            return self.refuse(planned::planned("functions as values are", "0.9", span));
        }
        if self.binds(&name.id) {
            return self.refuse(unassigned(&name.id, false, span));
        }
        if self.builtins.class(&name.id).is_some() {
            return self.refuse(planned::planned("classes as values are", "0.6", span));
        }
        let refusal = planned::name(&name.id, span).unwrap_or_else(|| undefined(&name.id, span));
        self.refuse(refusal)
    }

    /// Returns whether `ty` is a `range`, which only a `for` loop takes in this release.
    pub(crate) fn is_range(&self, ty: TypeId) -> bool {
        self.types
            .class_of(ty)
            .is_some_and(|class| self.types.class(class).name() == "range")
    }

    /// Returns how CPython's errors name the class of a value of type `ty`, as
    /// `type(x).__name__` does, such as `NoneType`; a type that is no one class, such as
    /// `int | None`, is written as Python writes the type.
    pub(super) fn class_name(&self, ty: TypeId) -> String {
        match self.types.class_of(ty) {
            Some(class) => self.types.class(class).name().to_owned(),
            None => self.types.display(ty),
        }
    }

    /// Returns a read of the variable at `place`. A module variable a function reads is
    /// read whenever the function is called, which the proof of the module's calls
    /// orders (ADR-0049); any other read follows the variable's assignment.
    fn read(&mut self, place: Target, span: typy_lexer::Span) -> Option<Expr> {
        let bound = self.bound(place);
        let (ty, assigned) = (bound.ty, bound.assigned);
        if self.types.get(ty) == &Type::Error {
            return None;
        }
        let reader = self.scope.as_ref().map(|scope| scope.function);
        let kind = match (place, reader) {
            (Target::Global(index), Some(reader)) => {
                self.functions[reader].reads.insert(index);
                ExprKind::Global(index)
            }
            _ if !assigned => {
                let name = bound.name.clone();
                let local = matches!(place, Target::Local(_));
                return self.refuse(unassigned(&name, local, span));
            }
            (Target::Global(index), None) => ExprKind::Global(index),
            (Target::Local(index), _) => ExprKind::Local(index),
        };
        Some(Expr {
            kind,
            ty,
            span: span.start()..span.end(),
        })
    }
}

/// Returns the refusal of a variable read before it is assigned, with CPython's message
/// for what it would raise: `UnboundLocalError` for a `local`, else `NameError`
/// (`TY2007`).
fn unassigned(name: &str, local: bool, span: typy_lexer::Span) -> Diagnostic {
    let (message, label) = if local {
        (
            format!(
                "cannot access local variable '{name}' where it is not associated with a value"
            ),
            "read before the function assigns it",
        )
    } else {
        (
            format!("name '{name}' is not defined"),
            "read before the module assigns it",
        )
    };
    Diagnostic::error(Code::POSSIBLY_UNASSIGNED, message, span.start()..span.end())
        .with_span_label(label)
}

/// Returns CPython's error for a name nothing binds (`TY2004`).
pub(crate) fn undefined(name: &str, span: typy_lexer::Span) -> Diagnostic {
    Diagnostic::error(
        Code::UNDEFINED_NAME,
        format!("name '{name}' is not defined"),
        span.start()..span.end(),
    )
}
