//! The stack of blocks a code unit has open, CPython's frame blocks: their limit, and the
//! unwinding of `return`, `break` and `continue`, which compiles each `finally` body it
//! leaves through again.

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast;

use super::{Checker, refusal};

/// The most blocks one code unit has open at once, CPython's `CO_MAXBLOCKS`.
const MAX_BLOCKS: usize = 21;

/// A block a code unit has open, CPython's `fblocktype`.
#[derive(Debug, Clone, Copy)]
pub(super) enum Frame<'tree> {
    WhileLoop,
    ForLoop,
    AsyncForLoop,
    /// The body of a `try` statement with handlers.
    TryExcept,
    /// The body of a `try` statement with a `finally`, which is compiled again where a
    /// `return`, a `break` or a `continue` leaves through it.
    FinallyTry(&'tree [ast::Stmt]),
    /// A `finally` body, compiled for when an exception leaves the `try` body.
    FinallyEnd,
    With,
    AsyncWith,
    /// The body of an exception handler.
    HandlerCleanup,
    /// A value a `return` keeps while a `finally` body runs.
    PopValue,
    /// The handlers of a `try` statement.
    ExceptionHandler,
    /// The handlers of a `try` statement with `except*`.
    ExceptionGroupHandler,
    /// An asynchronous `for` clause of a comprehension.
    AsyncComprehensionGenerator,
    /// The body of a generator or a coroutine.
    StopIteration,
}

impl Frame<'_> {
    /// Returns whether the block is a loop, which `break` and `continue` leave to.
    const fn is_loop(self) -> bool {
        matches!(self, Self::WhileLoop | Self::ForLoop | Self::AsyncForLoop)
    }
}

impl<'tree> Checker<'tree> {
    /// Opens `frame` in the current code unit, refusing a 22nd open block at `place`, as
    /// CPython's `_PyCompile_PushFBlock` does.
    pub(super) fn push_frame(
        &mut self,
        frame: Frame<'tree>,
        place: Option<Span>,
    ) -> Result<(), SyntaxError> {
        let frames = &mut self.unit().frames;
        if frames.len() >= MAX_BLOCKS {
            return Err(refusal("too many statically nested blocks", place));
        }
        frames.push(frame);
        Ok(())
    }

    /// Closes the innermost block of the current code unit.
    pub(super) fn pop_frame(&mut self) {
        self.unit().frames.pop();
    }

    /// Runs `walk` with `frame` open, opened at `place`.
    pub(super) fn in_frame(
        &mut self,
        frame: Frame<'tree>,
        place: Option<Span>,
        walk: impl FnOnce(&mut Self) -> Result<(), SyntaxError>,
    ) -> Result<(), SyntaxError> {
        self.push_frame(frame, place)?;
        walk(self)?;
        self.pop_frame();
        Ok(())
    }

    /// Leaves the open blocks from the innermost out, as CPython's
    /// `codegen_unwind_fblock_stack` does for a statement placed at `place`, and returns
    /// whether a loop stopped it, when `to_loop`. An `except*` handler refuses it, at
    /// `place` as the blocks left so far have changed it. `keeps_value` is whether a
    /// `return` holds a value while a `finally` body runs.
    pub(super) fn unwind_frames(
        &mut self,
        place: &mut Option<Span>,
        keeps_value: bool,
        to_loop: bool,
    ) -> Result<bool, SyntaxError> {
        let mut left = Vec::new();
        let found_loop = loop {
            let Some(&frame) = self.unit().frames.last() else {
                break false;
            };
            if matches!(frame, Frame::ExceptionGroupHandler) {
                return Err(refusal(
                    "'break', 'continue' and 'return' cannot appear in an except* block",
                    *place,
                ));
            }
            if to_loop && frame.is_loop() {
                break true;
            }
            self.pop_frame();
            self.unwind_frame(frame, place, keeps_value)?;
            left.push(frame);
        };
        self.unit().frames.extend(left.into_iter().rev());
        Ok(found_loop)
    }

    /// Leaves one block, as CPython's `codegen_unwind_fblock` does: a `try` body with a
    /// `finally` compiles that body again, and it and a `with` leave the statement with no
    /// place, as the code that runs then follows it.
    fn unwind_frame(
        &mut self,
        frame: Frame<'tree>,
        place: &mut Option<Span>,
        keeps_value: bool,
    ) -> Result<(), SyntaxError> {
        match frame {
            Frame::FinallyTry(body) => {
                if keeps_value {
                    self.in_frame(Frame::PopValue, *place, |checker| checker.visit_body(body))?;
                } else {
                    self.visit_body(body)?;
                }
                *place = None;
            }
            Frame::With | Frame::AsyncWith => *place = None,
            _ => {}
        }
        Ok(())
    }
}
