//! Comparisons, as Python makes them: `a < b` calls the left operand's `__lt__` or the
//! right operand's reflected `__gt__`, the first that takes the other operand giving the
//! result's type. When neither takes them, `==` and `!=` take `object`'s, which compare
//! the operands' identity, as CPython falls back to, and the orderings raise CPython's
//! `TypeError`. A chain, `a < b < c`, makes
//! each comparison of neighbours in turn, each operand evaluated once (EXP-06).

use typy_diagnostics::{Code, Diagnostic};
use typy_lexer::Span;
use typy_parser::ast::{self, Cmpop};
use typy_types::{ClassId, TypeId};

use super::operators::Attempt;
use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind, MethodRef};

/// Each comparison with how Python writes it, its method and its reflected method.
const OPERATORS: [(Cmpop, &str, &str, &str); 6] = [
    (Cmpop::Eq, "==", "__eq__", "__eq__"),
    (Cmpop::NotEq, "!=", "__ne__", "__ne__"),
    (Cmpop::Lt, "<", "__lt__", "__gt__"),
    (Cmpop::LtE, "<=", "__le__", "__ge__"),
    (Cmpop::Gt, ">", "__gt__", "__lt__"),
    (Cmpop::GtE, ">=", "__ge__", "__le__"),
];

impl Checker<'_> {
    /// Returns the typed form of `left OP right`, or of a chain such as `a < b < c`: every
    /// operand checked first, in order, then the method Python calls for each pair of
    /// neighbours. `is`, `is not`, `in` and `not in` are refused as planned.
    pub(super) fn compare(&mut self, comparison: &ast::ExprCompare) -> Option<Expr> {
        let span = comparison.span;
        let first = self.expression(&comparison.left);
        let rest: Vec<Option<Expr>> = comparison
            .comparators
            .iter()
            .map(|operand| self.expression(operand))
            .collect();
        let mut operands = vec![first?];
        operands.extend(rest.into_iter().collect::<Option<Vec<_>>>()?);
        let mut links = Vec::new();
        for (index, &operator) in comparison.ops.iter().enumerate() {
            let pair = (operands[index].ty, operands[index + 1].ty);
            match self.link(operator, pair, span) {
                Ok(link) => links.push(link),
                Err(refusal) => return self.refuse(refusal),
            }
        }
        let (_, _, ty) = links[links.len() - 1].clone();
        let kind = if let [(method, reflected, _)] = links.as_slice() {
            let right = operands
                .pop()
                .expect("a comparison has an operand on its right");
            let left = operands.pop().expect("and one on its left");
            ExprKind::BinaryOp {
                method: method.clone(),
                reflected: *reflected,
                left: Box::new(left),
                right: Box::new(right),
            }
        } else {
            ExprKind::Chain {
                operands,
                links: links
                    .into_iter()
                    .map(|(method, reflected, _)| (method, reflected))
                    .collect(),
            }
        };
        Some(Expr {
            kind,
            ty,
            span: span.start()..span.end(),
        })
    }

    /// Returns the method Python calls for `left OP right`, the operands of the types
    /// `pair`, whether it is the right operand's reflected one, and the type it gives; or
    /// the refusal: planned for `is`, `in` and the operators their methods a later release
    /// plans take, else CPython's `TypeError`, as when no method takes the operands.
    fn link(
        &mut self,
        operator: Cmpop,
        (left, right): (TypeId, TypeId),
        span: Span,
    ) -> Result<(MethodRef, bool, TypeId), Diagnostic> {
        let Some(&(_, symbol, method, reflected)) =
            OPERATORS.iter().find(|(known, ..)| *known == operator)
        else {
            let (feature, release) = match operator {
                Cmpop::In | Cmpop::NotIn => ("'in' and 'not in' are", "0.6"),
                _ => ("'is' and 'is not' are", "0.5"),
            };
            return Err(planned::planned(feature, release, span));
        };
        // An operand of a type that is no one class, a union, finds no method yet.
        let mut attempts = match (self.types.class_of(left), self.types.class_of(right)) {
            (Some(left_class), Some(right_class)) => {
                self.comparison_attempts(left_class, right_class, method, reflected)
            }
            _ => Vec::new(),
        };
        if matches!(operator, Cmpop::Eq | Cmpop::NotEq) && !attempts.is_empty() {
            // CPython's last resort, the identity of the operands.
            attempts.push(Attempt {
                class: self.class("object"),
                name: method,
                reflected: false,
            });
        }
        for attempt in &attempts {
            let other = if attempt.reflected { left } else { right };
            if let Some((method, ty)) = self.method_taking(attempt.class, attempt.name, other) {
                if self.bool_reaches(method.class, &[left, right]) {
                    return Err(planned::planned(
                        "comparisons of bool values are",
                        "0.5",
                        span,
                    ));
                }
                return Ok((method, attempt.reflected, ty));
            }
        }
        let planned = self.planned_operator(&attempts, (left, right), symbol, span);
        let union = if self.types.class_of(left).is_none() {
            left
        } else {
            right
        };
        let release = self.later_release(union);
        let (left, right) = (self.class_name(left), self.class_name(right));
        Err(planned.unwrap_or_else(|| match operator {
            // CPython compares the identity of operands no method takes.
            Cmpop::Eq | Cmpop::NotEq => planned::planned(
                &format!("comparing '{left}' and '{right}' with {symbol} is"),
                release,
                span,
            ),
            _ => Diagnostic::error(
                Code::UNSUPPORTED_OPERATION,
                format!("'{symbol}' not supported between instances of '{left}' and '{right}'"),
                span.start()..span.end(),
            ),
        }))
    }

    /// Returns the methods a comparison tries, in order, as CPython's rich comparison
    /// does: the right operand's reflected method first when its class derives from the
    /// left's, whether or not it defines the method anew, then the left's method, then
    /// the right's reflected method, which operands of one class try too.
    fn comparison_attempts<'name>(
        &self,
        left: ClassId,
        right: ClassId,
        method: &'name str,
        reflected: &'name str,
    ) -> Vec<Attempt<'name>> {
        let forward = Attempt {
            class: left,
            name: method,
            reflected: false,
        };
        let backward = Attempt {
            class: right,
            name: reflected,
            reflected: true,
        };
        if left != right && self.types.is_subclass(right, left) {
            vec![backward, forward]
        } else {
            vec![forward, backward]
        }
    }
}
