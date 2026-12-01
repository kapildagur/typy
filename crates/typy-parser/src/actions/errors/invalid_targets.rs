//! The target an assignment, a `del` statement or a `for` loop cannot take: CPython's
//! `_PyPegen_get_invalid_target` and `RAISE_SYNTAX_ERROR_INVALID_TARGET`.

use super::expression_name;
use crate::ast;
use crate::engine::Parser;

/// Which targets an invalid one was found among: CPython's `TARGETS_TYPE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetsType {
    /// The targets of an assignment or a `with` item.
    Star,
    /// The targets of a `del` statement.
    Del,
    /// The targets of a `for` loop or a comprehension.
    For,
}

impl<Memo> Parser<'_, Memo> {
    /// `RAISE_SYNTAX_ERROR_INVALID_TARGET`: an error at the first target in `targets` that
    /// cannot be assigned to or deleted; when there is none, the alternative fails.
    pub(crate) fn raise_invalid_target<T>(
        &mut self,
        targets_type: TargetsType,
        targets: &ast::Expr,
    ) -> Option<T> {
        let target = get_invalid_target(targets, targets_type)?;
        let verb = match targets_type {
            TargetsType::Star | TargetsType::For => "assign to",
            TargetsType::Del => "delete",
        };
        let message = format!("cannot {verb} {}", expression_name(target));
        self.raise_known_location(target, message)
    }
}

/// Returns the first target in `expression` that cannot be assigned to or deleted, as
/// CPython's `_PyPegen_get_invalid_target` finds it.
fn get_invalid_target(expression: &ast::Expr, targets_type: TargetsType) -> Option<&ast::Expr> {
    use ast::Expr as E;
    match expression {
        E::List(list) => list
            .elts
            .iter()
            .find_map(|element| get_invalid_target(element, targets_type)),
        E::Tuple(tuple) => tuple
            .elts
            .iter()
            .find_map(|element| get_invalid_target(element, targets_type)),
        E::Starred(starred) => {
            if targets_type == TargetsType::Del {
                return Some(expression);
            }
            get_invalid_target(&starred.value, targets_type)
        }
        E::Compare(compare) => {
            if targets_type != TargetsType::For {
                return Some(expression);
            }
            // `for a in b` reads `a in b` as a comparison, so its left side is the target;
            // after another operator, CPython finds no invalid target.
            if compare.ops.first() == Some(&ast::Cmpop::In) {
                return get_invalid_target(&compare.left, targets_type);
            }
            None
        }
        E::Name(_) | E::Subscript(_) | E::Attribute(_) => None,
        _ => Some(expression),
    }
}
