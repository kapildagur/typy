//! The drop of a syntax tree one expression at a time, so a tree of any depth drops on any
//! stack.
//!
//! An expression node drops its children itself. Each child that holds expressions of its
//! own, and that no other tree shares, moves to a list on the heap, and leaves the list
//! with its own such children moved out first, so no drop goes more than a level deep. A
//! name, a constant and a shared node stay where they are, as dropping them goes no
//! deeper, and a node whose children are all such drops without the list.
//!
//! `scripts/generate-ast.py` writes the `Subtrees` of each node that holds expressions, and
//! the `Drop` of each expression node among them.

use std::sync::{Arc, LazyLock};

use typy_lexer::Span;

use super::{ConstantValue, Expr, ExprConstant};

/// The expression left in a field whose child moved out: one constant that every tree
/// shares, so leaving it costs a count and never an allocation.
static VACANT: LazyLock<Expr> = LazyLock::new(|| {
    Expr::Constant(Arc::new(ExprConstant {
        value: ConstantValue::None,
        kind: None,
        span: Span::new(0, 0),
    }))
});

/// A node that holds expressions, which it gives up as it drops.
pub(crate) trait Subtrees {
    /// Moves into `out` each expression the node holds, in its fields or in its keywords,
    /// parameters and comprehensions, that holds expressions of its own and that no other
    /// tree shares.
    fn take_subtrees(&mut self, out: &mut Vec<Expr>);
}

/// Moves the subtrees of the node behind `node` into `out`, when no other tree shares it.
pub(crate) fn take_unique(node: &mut Arc<impl Subtrees>, out: &mut Vec<Expr>) {
    if let Some(node) = Arc::get_mut(node) {
        node.take_subtrees(out);
    }
}

/// Drops the expressions `node` holds one at a time, as `node` drops.
pub(crate) fn drop_subtrees(node: &mut impl Subtrees) {
    let mut pending = Vec::new();
    node.take_subtrees(&mut pending);
    while let Some(mut expression) = pending.pop() {
        expression.take_subtrees(&mut pending);
        // The expression drops here, and holds no subtree any more.
    }
}

/// Moves the expression of a field that always holds one into `out` when it is a subtree,
/// leaving `VACANT` in its place.
pub(crate) fn take_boxed(field: &mut Expr, out: &mut Vec<Expr>) {
    if field.is_subtree() {
        out.push(std::mem::replace(field, VACANT.clone()));
    }
}

/// Moves the expression of an optional field into `out` when it is a subtree.
pub(crate) fn take_optional(field: &mut Option<Box<Expr>>, out: &mut Vec<Expr>) {
    if let Some(child) = field.take_if(|child| child.is_subtree()) {
        out.push(*child);
    }
}

/// Moves the expressions of a list that are subtrees into `out`.
pub(crate) fn take_each(field: &mut Vec<Expr>, out: &mut Vec<Expr>) {
    out.extend(field.extract_if(.., Expr::is_subtree));
}

/// Moves the expressions of a list with gaps, such as a dict's keys, that are subtrees into
/// `out`.
pub(crate) fn take_each_optional(field: &mut Vec<Option<Expr>>, out: &mut Vec<Expr>) {
    let taken = field.extract_if(.., |child| child.as_mut().is_some_and(Expr::is_subtree));
    out.extend(taken.flatten());
}
