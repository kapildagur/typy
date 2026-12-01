//! Targets of assignments and deletions, and the parts of comprehensions errors point at.

use std::sync::Arc;

use crate::ast;

/// Returns `expression` as a target of `context`: a name, an attribute, a subscript, or a
/// tuple, list or starred target whose elements take the context too. Another expression
/// is returned as it is.
pub(crate) fn set_expr_context(expression: ast::Expr, context: ast::ExprContext) -> ast::Expr {
    use ast::Expr as E;
    match expression {
        E::Name(mut name) => {
            Arc::make_mut(&mut name).ctx = context;
            E::Name(name)
        }
        E::Tuple(mut tuple) => {
            let tuple_mut = Arc::make_mut(&mut tuple);
            tuple_mut.elts = set_seq_context(std::mem::take(&mut tuple_mut.elts), context);
            tuple_mut.ctx = context;
            E::Tuple(tuple)
        }
        E::List(mut list) => {
            let list_mut = Arc::make_mut(&mut list);
            list_mut.elts = set_seq_context(std::mem::take(&mut list_mut.elts), context);
            list_mut.ctx = context;
            E::List(list)
        }
        E::Subscript(mut subscript) => {
            Arc::make_mut(&mut subscript).ctx = context;
            E::Subscript(subscript)
        }
        E::Attribute(mut attribute) => {
            Arc::make_mut(&mut attribute).ctx = context;
            E::Attribute(attribute)
        }
        E::Starred(mut starred) => {
            let starred_mut = Arc::make_mut(&mut starred);
            // A copy of an expression is a count, as its node is shared.
            let value = (*starred_mut.value).clone();
            *starred_mut.value = set_expr_context(value, context);
            starred_mut.ctx = context;
            E::Starred(starred)
        }
        other => other,
    }
}

fn set_seq_context(elements: Vec<ast::Expr>, context: ast::ExprContext) -> Vec<ast::Expr> {
    elements
        .into_iter()
        .map(|element| set_expr_context(element, context))
        .collect()
}

/// Returns the last part of a comprehension clause: its last `if` condition, or else what
/// it iterates over.
pub(crate) fn get_last_comprehension_item(comprehension: &ast::Comprehension) -> &ast::Expr {
    comprehension.ifs.last().unwrap_or(&comprehension.iter)
}
