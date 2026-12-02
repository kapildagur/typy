//! The third pass, the checks CPython's code generator makes after the symbol table
//! (ADR-0031): it walks the module in `codegen.c`'s order, keeps the code units and the
//! stack of blocks each has open, and raises the code generator's errors.

mod comprehensions;
mod constants;
mod definitions;
mod docstrings;
mod expressions;
mod frames;
mod handlers;
mod patterns;
mod statements;
#[cfg(test)]
mod tests;

use typy_lexer::Span;
use typy_parser::ast::{self, ModModule};
use typy_parser::{ErrorClass, SyntaxError};

use crate::table::Blocks;

use frames::Frame;

/// Returns the first error CPython's code generator raises for `module`, whose blocks the
/// passes before made, read from `text`, under `from __future__ import annotations`
/// when `future_annotations`.
pub(crate) fn check_module(
    module: &ModModule,
    blocks: &Blocks,
    text: &str,
    future_annotations: bool,
) -> Result<(), SyntaxError> {
    let mut checker = Checker {
        blocks,
        text,
        future_annotations,
        units: Vec::new(),
    };
    checker.in_unit(Unit::new(UnitKind::Module), |checker| {
        checker.visit_scope_body(&module.body)
    })
}

/// The kind of a code unit, CPython's `COMPILE_SCOPE_*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitKind {
    Module,
    Class,
    Function,
    AsyncFunction,
    Lambda,
    Comprehension,
    /// An annotation scope, a type parameter scope or the value of a `type` statement.
    Annotations,
}

/// A code unit the code generator compiles: the module, a class body, a function, a
/// lambda, a comprehension it does not inline, or an annotation scope. Each has the stack
/// of blocks it has open, and a module or a class the annotations it defers.
#[derive(Debug)]
struct Unit<'tree> {
    kind: UnitKind,
    /// Whether the unit is a generator, CPython's `ste_generator`.
    generator: bool,
    /// Whether the unit is a coroutine, CPython's `ste_coroutine`.
    coroutine: bool,
    frames: Vec<Frame<'tree>>,
    /// The annotations of the simple names a module or a class annotates, which CPython
    /// compiles after the body, in an annotation scope.
    deferred: Vec<&'tree ast::Expr>,
}

impl Unit<'_> {
    /// Returns a unit of `kind` that is neither a generator nor a coroutine.
    const fn new(kind: UnitKind) -> Self {
        Self {
            kind,
            generator: false,
            coroutine: false,
            frames: Vec::new(),
            deferred: Vec::new(),
        }
    }

    /// Returns whether the unit is function-like, CPython's `_PyST_IsFunctionLike`: any but
    /// the module and a class.
    const fn is_function_like(&self) -> bool {
        !matches!(self.kind, UnitKind::Module | UnitKind::Class)
    }
}

/// The state of the third pass: the blocks of the passes before, the source text, the
/// module's future features and the code units being compiled, the innermost last.
struct Checker<'tree> {
    blocks: &'tree Blocks,
    text: &'tree str,
    future_annotations: bool,
    units: Vec<Unit<'tree>>,
}

impl<'tree> Checker<'tree> {
    /// Runs `walk` inside the code unit `unit`, as CPython's `codegen_enter_scope` and
    /// `_PyCompile_ExitScope` bracket a unit.
    fn in_unit(
        &mut self,
        unit: Unit<'tree>,
        walk: impl FnOnce(&mut Self) -> Result<(), SyntaxError>,
    ) -> Result<(), SyntaxError> {
        self.units.push(unit);
        let walked = walk(self);
        self.units.pop();
        walked
    }

    /// Returns the innermost code unit.
    fn unit(&mut self) -> &mut Unit<'tree> {
        self.units
            .last_mut()
            .expect("the walk is always inside the module's unit")
    }

    /// Returns whether the source between `first` and `second` holds no line break, so
    /// that both start on one line.
    fn on_one_line(&self, first: Span, second: Span) -> bool {
        let between = &self.text[first.start() as usize..second.start() as usize];
        !between.contains(['\n', '\r'])
    }

    /// Walks the body of a module or a class, as CPython's `codegen_body` does: its
    /// docstring, its statements, then the annotations it defers.
    fn visit_scope_body(&mut self, body: &'tree [ast::Stmt]) -> Result<(), SyntaxError> {
        let statements = docstrings::check_docstring(body)?;
        self.visit_body(statements)?;
        let deferred = std::mem::take(&mut self.unit().deferred);
        if deferred.is_empty() {
            return Ok(());
        }
        self.in_unit(Unit::new(UnitKind::Annotations), |checker| {
            deferred
                .into_iter()
                .try_for_each(|annotation| checker.visit_expr(annotation))
        })
    }
}

/// Returns a `SyntaxError` with `message` at `place`, or without a place where CPython
/// gives none (ADR-0034).
fn refusal(message: impl Into<String>, place: Option<Span>) -> SyntaxError {
    let message = message.into();
    match place {
        Some(span) => SyntaxError::new(ErrorClass::SyntaxError, message, span),
        None => SyntaxError::without_place(ErrorClass::SyntaxError, message),
    }
}
