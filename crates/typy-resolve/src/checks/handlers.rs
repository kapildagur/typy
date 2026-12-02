//! The statements that open blocks around a body of their own: `try` with its handlers and
//! its `finally`, `try` with `except*`, and `with`, as CPython's code generator compiles
//! them.

use typy_parser::SyntaxError;
use typy_parser::ast;

use super::frames::Frame;
use super::{Checker, refusal};

impl<'tree> Checker<'tree> {
    /// Walks a `try` statement, as CPython's `codegen_try` does: with a `finally`, its body
    /// and handlers inside a `try` block, then the `finally` body, compiled twice.
    pub(super) fn visit_try(&mut self, statement: &'tree ast::StmtTry) -> Result<(), SyntaxError> {
        if statement.finalbody.is_empty() {
            return self.visit_try_except(statement);
        }
        let place = Some(statement.span);
        self.in_frame(Frame::FinallyTry(&statement.finalbody), place, |checker| {
            if statement.handlers.is_empty() {
                checker.visit_body(&statement.body)
            } else {
                checker.visit_try_except(statement)
            }
        })?;
        self.visit_finally(&statement.finalbody)
    }

    /// Walks a `try` statement with `except*`, as CPython's `codegen_try_star` does.
    pub(super) fn visit_try_star(
        &mut self,
        statement: &'tree ast::StmtTryStar,
    ) -> Result<(), SyntaxError> {
        if statement.finalbody.is_empty() {
            return self.visit_try_star_except(statement);
        }
        // The grammar gives a `try` with `except*` one handler at least.
        let place = Some(statement.span);
        self.in_frame(Frame::FinallyTry(&statement.finalbody), place, |checker| {
            checker.visit_try_star_except(statement)
        })?;
        self.visit_finally(&statement.finalbody)
    }

    /// Walks a `finally` body as CPython compiles it: once for when the `try` body ends,
    /// once for when an exception leaves it.
    fn visit_finally(&mut self, finalbody: &'tree [ast::Stmt]) -> Result<(), SyntaxError> {
        self.visit_body(finalbody)?;
        self.in_frame(Frame::FinallyEnd, None, |checker| {
            checker.visit_body(finalbody)
        })
    }

    /// Walks the body, the `else` and the handlers of a `try` statement, in that order, as
    /// CPython's `codegen_try_except` does. A bare `except:` before the last handler is
    /// refused when the walk reaches it.
    fn visit_try_except(&mut self, statement: &'tree ast::StmtTry) -> Result<(), SyntaxError> {
        let place = Some(statement.span);
        self.in_frame(Frame::TryExcept, place, |checker| {
            checker.visit_body(&statement.body)
        })?;
        self.visit_body(&statement.orelse)?;
        let last = statement.handlers.len() - 1;
        self.in_frame(Frame::ExceptionHandler, place, |checker| {
            for (index, handler) in statement.handlers.iter().enumerate() {
                if handler.r#type.is_none() && index < last {
                    return Err(refusal(
                        "default 'except:' must be last",
                        Some(handler.span),
                    ));
                }
                checker.visit_handler(handler)?;
            }
            Ok(())
        })
    }

    /// Walks the body, the handlers and the `else` of a `try` statement with `except*`, in
    /// that order, as CPython's `codegen_try_star_except` does.
    fn visit_try_star_except(
        &mut self,
        statement: &'tree ast::StmtTryStar,
    ) -> Result<(), SyntaxError> {
        let place = Some(statement.span);
        self.in_frame(Frame::TryExcept, place, |checker| {
            checker.visit_body(&statement.body)
        })?;
        self.in_frame(Frame::ExceptionGroupHandler, place, |checker| {
            statement
                .handlers
                .iter()
                .try_for_each(|handler| checker.visit_handler(handler))
        })?;
        self.visit_body(&statement.orelse)
    }

    /// Walks an exception handler: its type, then its body inside a cleanup block.
    fn visit_handler(&mut self, handler: &'tree ast::ExceptHandler) -> Result<(), SyntaxError> {
        self.visit_optional(handler.r#type.as_deref())?;
        self.in_frame(Frame::HandlerCleanup, Some(handler.span), |checker| {
            checker.visit_body(&handler.body)
        })
    }

    /// Walks a `with` or an `async with`: each item's context, then, inside a block opened
    /// at that context, its target and the next item, and inside them all the body.
    pub(super) fn visit_with(
        &mut self,
        items: &'tree [ast::Withitem],
        body: &'tree [ast::Stmt],
        is_async: bool,
    ) -> Result<(), SyntaxError> {
        let Some((item, rest)) = items.split_first() else {
            return self.visit_body(body);
        };
        self.visit_expr(&item.context_expr)?;
        let frame = if is_async {
            Frame::AsyncWith
        } else {
            Frame::With
        };
        self.in_frame(frame, Some(item.context_expr.span()), |checker| {
            checker.visit_optional(item.optional_vars.as_deref())?;
            checker.visit_with(rest, body, is_async)
        })
    }
}
