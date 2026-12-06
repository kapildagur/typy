//! Comparisons, as Python makes them: `a < b` calls the left operand's `__lt__` or the
//! right operand's reflected `__gt__`, the first that takes the other operand giving the
//! result's type. When no method takes them, `==` and `!=` compare the operands'
//! identity, and the orderings raise CPython's `TypeError`.

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast::{self, Cmpop};
use typy_types::ClassId;

use super::operators::Attempt;
use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind};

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
    /// Returns the typed form of `left OP right`: every operand checked first, in order,
    /// then the method Python calls. A chain such as `a < b < c`, which stops at the
    /// first comparison that is false, is refused as planned until branches are, and so
    /// are `is`, `is not`, `in` and `not in`.
    pub(super) fn compare(&mut self, comparison: &ast::ExprCompare) -> Option<Expr> {
        let span = comparison.span;
        let left = self.expression(&comparison.left);
        let operands: Vec<Option<Expr>> = comparison
            .comparators
            .iter()
            .map(|operand| self.expression(operand))
            .collect();
        let (left, mut operands) = (left?, operands.into_iter().collect::<Option<Vec<_>>>()?);
        if operands.len() > 1 {
            return self.refuse(planned::planned("chained comparisons are", "0.5", span));
        }
        let right = operands
            .pop()
            .expect("a comparison has an operand on its right");
        let operator = comparison.ops[0];
        let Some(&(_, symbol, method, reflected)) =
            OPERATORS.iter().find(|(known, ..)| *known == operator)
        else {
            let (feature, release) = match operator {
                Cmpop::In | Cmpop::NotIn => ("'in' and 'not in' are", "0.6"),
                _ => ("'is' and 'is not' are", "0.5"),
            };
            return self.refuse(planned::planned(feature, release, span));
        };
        // An operand of a type that is no one class, a union, finds no method yet.
        let attempts = match (self.types.class_of(left.ty), self.types.class_of(right.ty)) {
            (Some(left_class), Some(right_class)) => {
                self.comparison_attempts(left_class, right_class, method, reflected)
            }
            _ => Vec::new(),
        };
        for attempt in &attempts {
            let other = if attempt.reflected { left.ty } else { right.ty };
            if let Some((method, ty)) = self.method_taking(attempt.class, attempt.name, other) {
                if self.bool_reaches(method.class, &[left.ty, right.ty]) {
                    return self.refuse(planned::planned(
                        "comparisons of bool values are",
                        "0.5",
                        span,
                    ));
                }
                return Some(Expr {
                    kind: ExprKind::BinaryOp {
                        method,
                        reflected: attempt.reflected,
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                    ty,
                    span: span.start()..span.end(),
                });
            }
        }
        let (left, right) = (self.class_name(left.ty), self.class_name(right.ty));
        let refusal = self
            .planned_operator(&attempts, symbol, span)
            .unwrap_or_else(|| match operator {
                // CPython compares the identity of operands no method takes.
                Cmpop::Eq | Cmpop::NotEq => planned::planned(
                    &format!("comparing '{left}' and '{right}' with {symbol} is"),
                    "0.5",
                    span,
                ),
                _ => Diagnostic::error(
                    Code::UNSUPPORTED_OPERATION,
                    format!("'{symbol}' not supported between instances of '{left}' and '{right}'"),
                    span.start()..span.end(),
                ),
            });
        self.refuse(refusal)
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
