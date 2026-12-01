//! Targets of assignments, deletions, loops and `with` items: the context an expression
//! takes as one.

use std::sync::Arc;

use crate::ast;

/// Returns `expression` as a target of `context`, as CPython's `_PyPegen_set_expr_context`:
/// a name, an attribute or a subscript takes the context, and a tuple, a list or a starred
/// expression gives it to its elements too. Another expression is returned as it is.
pub(crate) fn set_expr_context(mut expression: ast::Expr, context: ast::ExprContext) -> ast::Expr {
    set_context(&mut expression, context);
    expression
}

/// Gives `expression` the context `context`. A node shared with another copy, such as the
/// memo's, is copied first, so the other copy keeps its context.
fn set_context(expression: &mut ast::Expr, context: ast::ExprContext) {
    use ast::Expr as E;
    match expression {
        E::Name(name) => Arc::make_mut(name).ctx = context,
        E::Attribute(attribute) => Arc::make_mut(attribute).ctx = context,
        E::Subscript(subscript) => Arc::make_mut(subscript).ctx = context,
        E::Tuple(tuple) => {
            let tuple = Arc::make_mut(tuple);
            set_elements_context(&mut tuple.elts, context);
            tuple.ctx = context;
        }
        E::List(list) => {
            let list = Arc::make_mut(list);
            set_elements_context(&mut list.elts, context);
            list.ctx = context;
        }
        E::Starred(starred) => {
            let starred = Arc::make_mut(starred);
            set_context(&mut starred.value, context);
            starred.ctx = context;
        }
        _ => {}
    }
}

fn set_elements_context(elements: &mut [ast::Expr], context: ast::ExprContext) {
    for element in elements {
        set_context(element, context);
    }
}
