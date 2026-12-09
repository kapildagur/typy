//! Subscripts, `value[index]`, as Python calls them: the `__getitem__` the value's class
//! finds, on the class or a class it derives from, through the same lookup as the
//! operators, its overload taking the index. A slice is planned with the containers;
//! a value whose class has no `__getitem__` is CPython's `TypeError`.

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast;

use super::operators::Attempt;
use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind};

/// How CPython's error for an index of the wrong type names each class: a `str` as a
/// "string".
const INDEXED: [(&str, &str); 1] = [("str", "string")];

impl Checker<'_> {
    /// Returns the typed form of `value[index]`: the value checked, then the index, then
    /// the `__getitem__` Python calls, as a method of the value taking the index.
    pub(super) fn subscript(&mut self, subscript: &ast::ExprSubscript) -> Option<Expr> {
        let span = subscript.span;
        if let ast::Expr::Slice(slice) = subscript.slice.as_ref() {
            return self.refuse(planned::planned("slices are", "0.6", slice.span));
        }
        let value = self.expression(&subscript.value);
        let index = self.expression(&subscript.slice);
        let (value, index) = (value?, index?);
        let class = self.types.class_of(value.ty);
        let found = class.and_then(|class| self.method_taking(class, "__getitem__", index.ty));
        if let Some((method, ty)) = found {
            if self.bool_reaches(method.class, &[index.ty]) {
                let feature = "indexes of type 'bool' are";
                return self.refuse(planned::planned(feature, "0.5", span));
            }
            return Some(Expr {
                kind: ExprKind::BinaryOp {
                    method,
                    reflected: false,
                    left: Box::new(value),
                    right: Box::new(index),
                },
                ty,
                span: span.start()..span.end(),
            });
        }
        let attempts: Vec<Attempt<'_>> = class
            .map(|class| Attempt {
                class,
                name: "__getitem__",
                reflected: false,
            })
            .into_iter()
            .collect();
        let refusal = self
            .planned_operator(&attempts, (value.ty, index.ty), "[]", span)
            .unwrap_or_else(|| self.not_subscriptable(value.ty, index.ty, span));
        self.refuse(refusal)
    }

    /// Returns CPython's `TypeError` for `value[index]` of the types `value` and `index`:
    /// a value whose class has no `__getitem__` is not subscriptable, and one whose
    /// `__getitem__` takes no index of its type, as a `str` takes only an `int`, says so.
    fn not_subscriptable(
        &self,
        value: typy_types::TypeId,
        index: typy_types::TypeId,
        span: typy_lexer::Span,
    ) -> Diagnostic {
        let (class, index) = (self.class_name(value), self.class_name(index));
        let has_method = self
            .types
            .class_of(value)
            .and_then(|owner| self.find_method(owner, "__getitem__"))
            .is_some();
        let message = if has_method {
            let name = INDEXED
                .iter()
                .find(|(owner, _)| *owner == class)
                .map_or(class.as_str(), |&(_, name)| name);
            format!("{name} indices must be integers, not '{index}'")
        } else {
            format!("'{class}' object is not subscriptable")
        };
        Diagnostic::error(
            Code::UNSUPPORTED_OPERATION,
            message,
            span.start()..span.end(),
        )
    }
}
