//! Views of the tree that the passes read alike: a `def` and an `async def`, and the four
//! kinds of comprehension, each with the identity of its node.

use typy_lexer::Span;
use typy_parser::ast;

use crate::table::{Comprehension, NodeKey};

/// A `def` or an `async def`, read alike.
pub(crate) struct Function<'tree> {
    /// The identity of the node, by which the passes after the first find its block.
    pub(crate) key: NodeKey,
    pub(crate) name: &'tree str,
    pub(crate) args: &'tree ast::Arguments,
    pub(crate) body: &'tree [ast::Stmt],
    pub(crate) decorators: &'tree [ast::Expr],
    pub(crate) returns: Option<&'tree ast::Expr>,
    pub(crate) type_params: &'tree [ast::TypeParam],
    pub(crate) span: Span,
    pub(crate) is_async: bool,
}

impl<'tree> From<&'tree ast::StmtFunctionDef> for Function<'tree> {
    fn from(function: &'tree ast::StmtFunctionDef) -> Self {
        Self {
            key: NodeKey::of(function),
            name: &function.name,
            args: &function.args,
            body: &function.body,
            decorators: &function.decorator_list,
            returns: function.returns.as_deref(),
            type_params: &function.type_params,
            span: function.span,
            is_async: false,
        }
    }
}

impl<'tree> From<&'tree ast::StmtAsyncFunctionDef> for Function<'tree> {
    fn from(function: &'tree ast::StmtAsyncFunctionDef) -> Self {
        Self {
            key: NodeKey::of(function),
            name: &function.name,
            args: &function.args,
            body: &function.body,
            decorators: &function.decorator_list,
            returns: function.returns.as_deref(),
            type_params: &function.type_params,
            span: function.span,
            is_async: true,
        }
    }
}

/// The parts of a comprehension or a generator expression, read alike.
pub(crate) struct Comprehended<'tree> {
    /// The identity of the node, by which the passes after the first find its block.
    pub(crate) key: NodeKey,
    pub(crate) kind: Comprehension,
    pub(crate) generators: &'tree [ast::Comprehension],
    pub(crate) element: &'tree ast::Expr,
    pub(crate) value: Option<&'tree ast::Expr>,
    pub(crate) span: Span,
}

impl<'tree> Comprehended<'tree> {
    pub(crate) fn generator(expression: &'tree ast::ExprGeneratorExp, span: Span) -> Self {
        Self::of(
            NodeKey::of(expression),
            Comprehension::Generator,
            &expression.generators,
            &expression.elt,
            None,
            span,
        )
    }

    pub(crate) fn list(expression: &'tree ast::ExprListComp, span: Span) -> Self {
        Self::of(
            NodeKey::of(expression),
            Comprehension::List,
            &expression.generators,
            &expression.elt,
            None,
            span,
        )
    }

    pub(crate) fn set(expression: &'tree ast::ExprSetComp, span: Span) -> Self {
        Self::of(
            NodeKey::of(expression),
            Comprehension::Set,
            &expression.generators,
            &expression.elt,
            None,
            span,
        )
    }

    /// A dict comprehension: its key is the element, and its value the value.
    pub(crate) fn dict(expression: &'tree ast::ExprDictComp, span: Span) -> Self {
        let value = expression.value.as_deref();
        Self::of(
            NodeKey::of(expression),
            Comprehension::Dict,
            &expression.generators,
            &expression.key,
            value,
            span,
        )
    }

    const fn of(
        key: NodeKey,
        kind: Comprehension,
        generators: &'tree [ast::Comprehension],
        element: &'tree ast::Expr,
        value: Option<&'tree ast::Expr>,
        span: Span,
    ) -> Self {
        Self {
            key,
            kind,
            generators,
            element,
            value,
            span,
        }
    }
}
