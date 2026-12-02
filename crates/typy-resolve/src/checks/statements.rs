//! Statements, as CPython's `codegen_visit_stmt` compiles them: assignments in the order
//! of their evaluation, loops with their blocks, and `return`, `break` and `continue`,
//! which unwind the blocks they leave.

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast;

use super::frames::Frame;
use super::{Checker, refusal};
use crate::tree::Function;

impl<'tree> Checker<'tree> {
    /// Walks the statements of a body in order.
    pub(super) fn visit_body(&mut self, body: &'tree [ast::Stmt]) -> Result<(), SyntaxError> {
        body.iter()
            .try_for_each(|statement| self.visit_stmt(statement))
    }

    /// Walks `statement` as CPython's `codegen_visit_stmt` does.
    fn visit_stmt(&mut self, statement: &'tree ast::Stmt) -> Result<(), SyntaxError> {
        match statement {
            ast::Stmt::FunctionDef(function) => self.visit_function(&Function::from(&**function)),
            ast::Stmt::AsyncFunctionDef(function) => {
                self.visit_function(&Function::from(&**function))
            }
            ast::Stmt::ClassDef(class) => self.visit_class(class),
            ast::Stmt::TypeAlias(alias) => self.visit_type_alias(alias),
            ast::Stmt::Return(statement) => self.visit_return(statement),
            ast::Stmt::Delete(statement) => self.visit_exprs(&statement.targets),
            ast::Stmt::Assign(statement) => {
                self.visit_expr(&statement.value)?;
                self.visit_exprs(&statement.targets)
            }
            ast::Stmt::AugAssign(statement) => self.visit_augmented_assignment(statement),
            ast::Stmt::AnnAssign(statement) => self.visit_annotated_assignment(statement),
            ast::Stmt::For(statement) => {
                self.in_frame(Frame::ForLoop, Some(statement.span), |checker| {
                    checker.visit_expr(&statement.iter)?;
                    checker.visit_expr(&statement.target)?;
                    checker.visit_body(&statement.body)
                })?;
                self.visit_body(&statement.orelse)
            }
            ast::Stmt::AsyncFor(statement) => {
                self.visit_expr(&statement.iter)?;
                self.in_frame(Frame::AsyncForLoop, Some(statement.span), |checker| {
                    checker.visit_expr(&statement.target)?;
                    checker.visit_body(&statement.body)
                })?;
                self.visit_body(&statement.orelse)
            }
            ast::Stmt::While(statement) => {
                self.in_frame(Frame::WhileLoop, Some(statement.span), |checker| {
                    checker.visit_expr(&statement.test)?;
                    checker.visit_body(&statement.body)
                })?;
                self.visit_body(&statement.orelse)
            }
            ast::Stmt::If(statement) => {
                self.visit_expr(&statement.test)?;
                self.visit_body(&statement.body)?;
                self.visit_body(&statement.orelse)
            }
            ast::Stmt::With(statement) => self.visit_with(&statement.items, &statement.body, false),
            ast::Stmt::AsyncWith(statement) => {
                self.visit_with(&statement.items, &statement.body, true)
            }
            ast::Stmt::Match(statement) => self.visit_match(statement),
            ast::Stmt::Raise(statement) => {
                if let Some(exception) = &statement.exc {
                    self.visit_expr(exception)?;
                    self.visit_optional(statement.cause.as_deref())?;
                }
                Ok(())
            }
            ast::Stmt::Try(statement) => self.visit_try(statement),
            ast::Stmt::TryStar(statement) => self.visit_try_star(statement),
            ast::Stmt::Assert(statement) => {
                self.visit_expr(&statement.test)?;
                self.visit_optional(statement.msg.as_deref())
            }
            // A constant statement, a docstring among them, is not compiled.
            ast::Stmt::Expr(statement) if matches!(*statement.value, ast::Expr::Constant(_)) => {
                Ok(())
            }
            ast::Stmt::Expr(statement) => self.visit_expr(&statement.value),
            ast::Stmt::Break(statement) => self.visit_break(statement.span, "'break' outside loop"),
            ast::Stmt::Continue(statement) => {
                self.visit_break(statement.span, "'continue' not properly in loop")
            }
            // CPython's checks of a lazy import repeat the first pass's, which refuse first.
            ast::Stmt::Import(_)
            | ast::Stmt::ImportFrom(_)
            | ast::Stmt::Global(_)
            | ast::Stmt::Nonlocal(_)
            | ast::Stmt::Pass(_) => Ok(()),
        }
    }

    /// Walks `return`: refused outside a function and, with a value, in an asynchronous
    /// generator; then its value, unless a constant, and the blocks it leaves. Those place
    /// an error at a constant value on the statement's line, else at the statement.
    fn visit_return(&mut self, statement: &'tree ast::StmtReturn) -> Result<(), SyntaxError> {
        let unit = self.unit();
        if !unit.is_function_like() {
            return Err(refusal("'return' outside function", Some(statement.span)));
        }
        let value = statement.value.as_deref();
        if value.is_some() && unit.coroutine && unit.generator {
            return Err(refusal(
                "'return' with value in async generator",
                Some(statement.span),
            ));
        }
        let mut place = Some(statement.span);
        let keeps_value = match value {
            Some(constant @ ast::Expr::Constant(_)) => {
                if self.on_one_line(statement.span, constant.span()) {
                    place = Some(constant.span());
                }
                false
            }
            Some(value) => {
                self.visit_expr(value)?;
                true
            }
            None => false,
        };
        self.unwind_frames(&mut place, keeps_value, false).map(drop)
    }

    /// Walks `break` or `continue`, placed at `span`: it leaves the blocks inside the
    /// innermost loop, and is refused with `outside_loop` when there is none.
    fn visit_break(&mut self, span: Span, outside_loop: &str) -> Result<(), SyntaxError> {
        if self.unwind_frames(&mut Some(span), false, true)? {
            return Ok(());
        }
        Err(refusal(outside_loop, Some(span)))
    }

    /// Walks an augmented assignment: the parts of its target it reads, then its value.
    fn visit_augmented_assignment(
        &mut self,
        statement: &'tree ast::StmtAugAssign,
    ) -> Result<(), SyntaxError> {
        match &*statement.target {
            ast::Expr::Attribute(attribute) => self.visit_expr(&attribute.value)?,
            ast::Expr::Subscript(subscript) => {
                self.visit_expr(&subscript.value)?;
                self.visit_expr(&subscript.slice)?;
            }
            _ => {}
        }
        self.visit_expr(&statement.value)
    }

    /// Walks an annotated assignment, as CPython's `codegen_annassign` does: its value and
    /// target; the annotation of a simple name of a module or a class, deferred to the end
    /// of the body unless annotations are strings; and, without a value, the parts of an
    /// attribute or a subscript target. No other annotation is compiled.
    fn visit_annotated_assignment(
        &mut self,
        statement: &'tree ast::StmtAnnAssign,
    ) -> Result<(), SyntaxError> {
        if let Some(value) = &statement.value {
            self.visit_expr(value)?;
            self.visit_expr(&statement.target)?;
        }
        let without_value = statement.value.is_none();
        match &*statement.target {
            ast::Expr::Name(_) => {
                let future = self.future_annotations;
                let unit = self.unit();
                let defers = matches!(unit.kind, super::UnitKind::Module | super::UnitKind::Class);
                if statement.simple != 0 && defers && !future {
                    unit.deferred.push(&statement.annotation);
                }
                Ok(())
            }
            ast::Expr::Attribute(attribute) if without_value => self.visit_expr(&attribute.value),
            ast::Expr::Subscript(subscript) if without_value => {
                self.visit_expr(&subscript.value)?;
                self.visit_annotated_slice(&subscript.slice)
            }
            _ => Ok(()),
        }
    }

    /// Walks the slice of an annotated subscript target without a value, as CPython's
    /// `codegen_check_ann_subscr` does: a slice by its bounds, a tuple by its elements.
    fn visit_annotated_slice(&mut self, slice: &'tree ast::Expr) -> Result<(), SyntaxError> {
        match slice {
            ast::Expr::Slice(slice) => {
                self.visit_optional(slice.lower.as_deref())?;
                self.visit_optional(slice.upper.as_deref())?;
                self.visit_optional(slice.step.as_deref())
            }
            ast::Expr::Tuple(tuple) => tuple
                .elts
                .iter()
                .try_for_each(|element| self.visit_annotated_slice(element)),
            other => self.visit_expr(other),
        }
    }

    /// Walks a `match` statement: its subject, then each case's guard and body.
    fn visit_match(&mut self, statement: &'tree ast::StmtMatch) -> Result<(), SyntaxError> {
        self.visit_expr(&statement.subject)?;
        for case in &statement.cases {
            self.visit_optional(case.guard.as_deref())?;
            self.visit_body(&case.body)?;
        }
        Ok(())
    }
}
