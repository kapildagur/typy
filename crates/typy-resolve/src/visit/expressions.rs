//! Expressions, as CPython's `symtable_visit_expr` walks them, with comprehensions and the
//! scope a walrus inside one binds in.

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast::{self, ExprContext};

use super::{Visitor, check_name, name_of, syntax_error};
use crate::table::{Comprehension, Flags, NodeKey, TableKind};
use crate::tree::Comprehended;

/// Refuses the keyword `__debug__=` of a call or a class definition.
pub(crate) fn check_keywords(keywords: &[ast::Keyword]) -> Result<(), SyntaxError> {
    for keyword in keywords {
        if let Some(name) = &keyword.arg {
            check_name(name, keyword.span, ExprContext::Store)?;
        }
    }
    Ok(())
}

impl Visitor {
    /// Walks each expression in order.
    pub(crate) fn visit_exprs(&mut self, expressions: &[ast::Expr]) -> Result<(), SyntaxError> {
        expressions
            .iter()
            .try_for_each(|expression| self.visit_expr(expression))
    }

    /// Walks each expression that is there, in order, as CPython's `VISIT_SEQ_WITH_NULL`.
    pub(crate) fn visit_optional_exprs(
        &mut self,
        expressions: &[Option<ast::Expr>],
    ) -> Result<(), SyntaxError> {
        expressions
            .iter()
            .flatten()
            .try_for_each(|expression| self.visit_expr(expression))
    }

    /// Walks an expression if there is one.
    pub(crate) fn visit_optional(
        &mut self,
        expression: Option<&ast::Expr>,
    ) -> Result<(), SyntaxError> {
        expression.map_or(Ok(()), |expression| self.visit_expr(expression))
    }

    /// Walks `expression` as CPython's `symtable_visit_expr` does.
    pub(crate) fn visit_expr(&mut self, expression: &ast::Expr) -> Result<(), SyntaxError> {
        let span = expression.span();
        self.descend(span)?;
        match expression {
            ast::Expr::NamedExpr(named) => {
                self.raise_if_annotation_block("named expression", span)?;
                self.visit_named(named, span)?;
            }
            ast::Expr::BoolOp(operation) => self.visit_exprs(&operation.values)?,
            ast::Expr::BinOp(operation) => {
                self.visit_expr(&operation.left)?;
                self.visit_expr(&operation.right)?;
            }
            ast::Expr::UnaryOp(operation) => self.visit_expr(&operation.operand)?,
            ast::Expr::Lambda(lambda) => {
                self.visit_exprs(&lambda.args.defaults)?;
                self.visit_optional_exprs(&lambda.args.kw_defaults)?;
                let block = self.enter_block("<lambda>", TableKind::Function, span.start());
                self.blocks.bind(NodeKey::of(lambda.as_ref()), block);
                self.visit_arguments(&lambda.args)?;
                self.visit_expr(&lambda.body)?;
                self.exit_block();
            }
            ast::Expr::IfExp(choice) => {
                self.visit_expr(&choice.test)?;
                self.visit_expr(&choice.body)?;
                self.visit_expr(&choice.orelse)?;
            }
            ast::Expr::Dict(dict) => {
                self.visit_optional_exprs(&dict.keys)?;
                self.visit_exprs(&dict.values)?;
            }
            ast::Expr::Set(set) => self.visit_exprs(&set.elts)?,
            ast::Expr::GeneratorExp(generator) => {
                self.visit_comprehension(&Comprehended::generator(generator, span))?;
            }
            ast::Expr::ListComp(list) => {
                self.visit_comprehension(&Comprehended::list(list, span))?;
            }
            ast::Expr::SetComp(set) => {
                self.visit_comprehension(&Comprehended::set(set, span))?;
            }
            ast::Expr::DictComp(dict) => {
                self.visit_comprehension(&Comprehended::dict(dict, span))?;
            }
            ast::Expr::Yield(expression) => {
                self.visit_yield(expression.value.as_deref(), span)?;
            }
            ast::Expr::YieldFrom(expression) => self.visit_yield(Some(&expression.value), span)?,
            ast::Expr::Await(expression) => self.visit_await(&expression.value, span)?,
            ast::Expr::Compare(comparison) => {
                self.visit_expr(&comparison.left)?;
                self.visit_exprs(&comparison.comparators)?;
            }
            ast::Expr::Call(call) => {
                self.visit_expr(&call.func)?;
                self.visit_exprs(&call.args)?;
                check_keywords(&call.keywords)?;
                for keyword in &call.keywords {
                    self.visit_expr(&keyword.value)?;
                }
            }
            ast::Expr::FormattedValue(field) => {
                self.visit_expr(&field.value)?;
                self.visit_optional(field.format_spec.as_deref())?;
            }
            ast::Expr::Interpolation(field) => {
                self.visit_expr(&field.value)?;
                self.visit_optional(field.format_spec.as_deref())?;
            }
            ast::Expr::JoinedStr(string) => self.visit_exprs(&string.values)?,
            ast::Expr::TemplateStr(string) => self.visit_exprs(&string.values)?,
            ast::Expr::Constant(_) => {}
            ast::Expr::Attribute(attribute) => {
                check_name(&attribute.attr, span, attribute.ctx)?;
                self.visit_expr(&attribute.value)?;
            }
            ast::Expr::Subscript(subscript) => {
                self.visit_expr(&subscript.value)?;
                self.visit_expr(&subscript.slice)?;
            }
            ast::Expr::Starred(starred) => self.visit_expr(&starred.value)?,
            ast::Expr::Slice(slice) => {
                self.visit_optional(slice.lower.as_deref())?;
                self.visit_optional(slice.upper.as_deref())?;
                self.visit_optional(slice.step.as_deref())?;
            }
            ast::Expr::Name(name) => self.visit_name(name, span)?,
            ast::Expr::List(list) => self.visit_exprs(&list.elts)?,
            ast::Expr::Tuple(tuple) => self.visit_exprs(&tuple.elts)?,
        }
        self.ascend();
        Ok(())
    }

    /// Records a name: a load as a use and a store or deletion as a binding, but nothing in
    /// an annotation CPython never evaluates. A load of `__debug__` records nothing, as
    /// CPython's preprocessing has made it a constant (ADR-0032). A load of `super` in a
    /// function-like block also uses `__class__`.
    fn visit_name(&mut self, name: &ast::ExprName, span: Span) -> Result<(), SyntaxError> {
        let block = self.here();
        if block.in_unevaluated_annotation {
            return Ok(());
        }
        let function_like = block.kind.is_function_like();
        let load = name.ctx == ExprContext::Load;
        if load && name.id == "__debug__" {
            return Ok(());
        }
        let flags = if load { Flags::USE } else { Flags::DEF_LOCAL };
        self.add_def_ctx(&name.id, flags, span, name.ctx)?;
        if load && function_like && name.id == "super" {
            self.add_def("__class__", Flags::USE, span)?;
        }
        Ok(())
    }

    /// Walks `yield` or `yield from`, which makes the block a generator, and is refused in
    /// an annotation or type scope and in a comprehension.
    fn visit_yield(&mut self, value: Option<&ast::Expr>, span: Span) -> Result<(), SyntaxError> {
        self.raise_if_annotation_block("yield expression", span)?;
        self.visit_optional(value)?;
        let block = self.here();
        block.generator = true;
        let refused = match block.comprehension {
            None => return Ok(()),
            Some(Comprehension::List) => "'yield' inside list comprehension",
            Some(Comprehension::Set) => "'yield' inside set comprehension",
            Some(Comprehension::Dict) => "'yield' inside dict comprehension",
            Some(Comprehension::Generator) => "'yield' inside generator expression",
        };
        Err(syntax_error(refused, span))
    }

    /// Walks `await`, which makes the block a coroutine, and is refused in an annotation
    /// or type scope, outside a function-like block, and in one that is no `async def` and
    /// no comprehension.
    fn visit_await(&mut self, value: &ast::Expr, span: Span) -> Result<(), SyntaxError> {
        self.raise_if_annotation_block("await expression", span)?;
        let block = self.here();
        if !block.kind.is_function_like() {
            return Err(syntax_error("'await' outside function", span));
        }
        // The function-like blocks that are no function were refused above, so this one
        // is an `async def` when it is a coroutine, as CPython's `IS_ASYNC_DEF` asks.
        if !block.coroutine && block.comprehension.is_none() {
            return Err(syntax_error("'await' outside async function", span));
        }
        self.visit_expr(value)?;
        self.here().coroutine = true;
        Ok(())
    }

    /// Refuses `what`, a walrus, `yield` or `await`, in an annotation or type scope, as
    /// CPython's `symtable_raise_if_annotation_block` does.
    fn raise_if_annotation_block(&mut self, what: &str, span: Span) -> Result<(), SyntaxError> {
        let block = self.here();
        let refused = match block.kind {
            TableKind::Annotation => format!("{what} cannot be used within an annotation"),
            TableKind::TypeVariable => format!(
                "{what} cannot be used within {}",
                block.scope_info.unwrap_or_default()
            ),
            TableKind::TypeAlias => format!("{what} cannot be used within a type alias"),
            TableKind::TypeParameters => {
                format!("{what} cannot be used within the definition of a generic")
            }
            _ => return Ok(()),
        };
        Err(syntax_error(refused, span))
    }

    /// Walks a walrus: refused in a comprehension's iterable; in a comprehension, its
    /// target binds in the block around it; then its value and its target.
    fn visit_named(&mut self, named: &ast::ExprNamedExpr, span: Span) -> Result<(), SyntaxError> {
        let block = self.here();
        if block.comp_iter_expr > 0 {
            return Err(syntax_error(
                "assignment expression cannot be used in a comprehension iterable expression",
                span,
            ));
        }
        if block.comprehension.is_some() {
            self.extend_named_scope(name_of(&named.target), named.target.span())?;
        }
        self.visit_expr(&named.value)?;
        self.visit_expr(&named.target)
    }
}
