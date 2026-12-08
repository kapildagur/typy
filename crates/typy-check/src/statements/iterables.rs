//! The iterable of a `for` (CST-03): in this release a call of `range`, taken apart into
//! its start, stop and step. The step is an integer literal other than zero, so the
//! direction of the loop is known before it runs, and the `ValueError` CPython raises for
//! a step of zero waits for exceptions. An iterable whose class the stub gives a planned
//! `__iter__`, such as `str`, is planned with its release; one whose class has none, such
//! as `int`, is CPython's `TypeError`, "'int' object is not iterable".

use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::Span;
use typy_parser::ast;
use typy_types::TypeId;

use crate::planned;
use crate::program::Checker;
use crate::typed::{Constant, Expr, ExprKind};

/// The arguments of the call of `range` a `for` iterates over.
pub(super) struct RangeParts {
    /// The first value, or none for 0.
    pub(super) start: Option<Expr>,
    /// The bound the values approach and never reach.
    pub(super) stop: Expr,
    /// The step, or none for 1.
    pub(super) step: Option<Expr>,
    /// Whether the step is negative.
    pub(super) descending: bool,
}

impl Checker<'_> {
    /// Returns the start, the stop and the step of `iterable`, a call of `range`, or
    /// nothing when it is refused, with its diagnostics recorded.
    pub(super) fn range(&mut self, iterable: &ast::Expr) -> Option<RangeParts> {
        // The call is checked as a call, not as a value, which a range may not be yet.
        let typed = match iterable {
            ast::Expr::Call(call) => self.call(call)?,
            other => self.expression(other)?,
        };
        let span = iterable.span();
        let arguments = match typed.kind {
            ExprKind::Call { arguments, .. } if self.is_range(typed.ty) => arguments,
            _ => return self.refuse(self.not_iterable(typed.ty, span)),
        };
        let mut arguments = arguments.into_iter();
        let first = arguments
            .next()
            .expect("range() takes one argument or more");
        let parts = match arguments.next() {
            Some(bound) => RangeParts {
                start: Some(first),
                stop: bound,
                step: arguments.next(),
                descending: false,
            },
            None => RangeParts {
                start: None,
                stop: first,
                step: None,
                descending: false,
            },
        };
        let Some(step) = &parts.step else {
            return Some(parts);
        };
        let Some(descending) = literal_step(step) else {
            let place = step.span();
            let feature = "range() with a step other than a non-zero integer literal is";
            let place = Span::new(place.start, place.end);
            return self.refuse(planned::planned(feature, "0.5", place));
        };
        Some(RangeParts {
            descending,
            ..parts
        })
    }

    /// Returns the refusal of a `for` over a value of type `ty`, written at `span`: as
    /// planned when its class finds an `__iter__` a later release plans, else CPython's
    /// `TypeError`.
    fn not_iterable(&self, ty: TypeId, span: Span) -> Diagnostic {
        let class = self.class_name(ty);
        let release = self
            .types
            .class_of(ty)
            .and_then(|owner| self.find_method(owner, "__iter__"))
            .and_then(|found| found.planned.first())
            .map(|planned| planned.release.clone());
        match release {
            Some(release) => {
                let feature = format!("for loops over '{class}' values are");
                planned::planned(&feature, &release, span)
            }
            None => Diagnostic::error(
                Code::UNSUPPORTED_OPERATION,
                format!("'{class}' object is not iterable"),
                span.start()..span.end(),
            ),
        }
    }
}

/// Returns whether `step`, an integer literal other than zero or one with `-` before it,
/// is negative, or `None` for any other step.
fn literal_step(step: &Expr) -> Option<bool> {
    let (literal, descending) = match step.kind() {
        ExprKind::UnaryOp { method, operand } if method.name == "__neg__" => (operand.kind(), true),
        kind => (kind, false),
    };
    match literal {
        ExprKind::Constant(Constant::Int(value)) if value.to_u64() != Some(0) => Some(descending),
        _ => None,
    }
}
