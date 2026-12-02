//! The first pass of the symbol table, CPython's `symtable_visit_*` (ADR-0030): it walks a
//! module in CPython's order and records, block by block, what each name is.

mod comprehensions;
mod definitions;
mod expressions;
mod future;
mod patterns;
mod statements;
#[cfg(test)]
mod tests;

use std::borrow::Cow;

use typy_lexer::Span;
use typy_parser::ast::{self, ExprContext};
use typy_parser::{ErrorClass, SyntaxError};

use crate::mangle::mangle;
use crate::table::{Block, BlockId, Blocks, Directive, Flags, TableKind};

pub(crate) use future::FutureFeatures;

/// How deep the walk goes into nested expressions before it refuses the source. CPython's
/// compiler refuses a chain of operations somewhere between 22,674 and 47,409 levels deep,
/// by its build; this is deeper than any it compiles. CPython counts statements, patterns
/// and type parameters too, but they never come near the limit: statements nest no deeper
/// than the 100 levels of indentation the lexer allows, and patterns and type parameters
/// no deeper than its 200 nested brackets.
pub(crate) const MAX_DEPTH: usize = 50_000;

/// Walks a module as CPython's first pass walks it, and returns the blocks it records, or
/// the first error the pass raises.
pub(crate) fn visit_module(module: &ast::ModModule) -> Result<Visitor, SyntaxError> {
    let mut visitor = Visitor::new(FutureFeatures::of(module));
    visitor.visit_body(&module.body)?;
    Ok(visitor)
}

/// The state of the first pass, CPython's `struct symtable`: the blocks made so far, the
/// stack of blocks the walk entered inside the module, the module's block, the class whose
/// names are mangled, the module's future features, and how deep the walk is.
#[derive(Debug)]
pub(crate) struct Visitor {
    pub(crate) blocks: Blocks,
    stack: Vec<BlockId>,
    module: BlockId,
    /// The innermost class around the walk, CPython's `st_private`.
    pub(crate) private: Option<String>,
    future: FutureFeatures,
    depth: usize,
}

impl Visitor {
    /// Returns a visitor in the module's block, named `top` as CPython names it.
    pub(crate) fn new(future: FutureFeatures) -> Self {
        let mut blocks = Blocks::default();
        let module = blocks.push(Block::new(TableKind::Module, "top".to_owned(), None));
        Self {
            blocks,
            stack: Vec::new(),
            module,
            private: None,
            future,
            depth: 0,
        }
    }

    /// Returns the block the walk is in, to read or change.
    pub(crate) fn here(&mut self) -> &mut Block {
        let current = self.current();
        &mut self.blocks[current]
    }

    /// Returns the blocks the walk entered inside the module, the outermost first.
    fn entered(&self) -> impl DoubleEndedIterator<Item = BlockId> + '_ {
        self.stack.iter().copied()
    }

    /// Goes one level deeper into an expression, CPython's `ENTER_RECURSIVE`, and refuses
    /// one deeper than `MAX_DEPTH` at the node `span` places.
    pub(crate) fn descend(&mut self, span: Span) -> Result<(), SyntaxError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(SyntaxError::new(
                ErrorClass::RecursionError,
                "maximum recursion depth exceeded during compilation".to_owned(),
                span,
            ));
        }
        Ok(())
    }

    /// Comes back up one level, CPython's `LEAVE_RECURSIVE`.
    pub(crate) const fn ascend(&mut self) {
        self.depth -= 1;
    }

    /// Runs `walk` with the current block in a statement that may not run, and, when
    /// `trying`, in a `try` statement, as CPython's `ENTER_CONDITIONAL_BLOCK` and
    /// `ENTER_TRY_BLOCK` mark it, then gives the block back the marks it had.
    pub(crate) fn in_conditional(
        &mut self,
        trying: bool,
        walk: impl FnOnce(&mut Self) -> Result<(), SyntaxError>,
    ) -> Result<(), SyntaxError> {
        let block = self.here();
        let marks = (block.in_conditional, block.in_try);
        block.in_conditional = true;
        block.in_try |= trying;
        let walked = walk(self);
        let block = self.here();
        (block.in_conditional, block.in_try) = marks;
        walked
    }

    /// Returns the module's block.
    pub(crate) const fn module(&self) -> BlockId {
        self.module
    }

    /// Returns whether the module opens with `from __future__ import annotations`, under
    /// which CPython compiles no annotation.
    pub(crate) const fn future_annotations(&self) -> bool {
        self.future.annotations
    }

    /// Returns the blocks the walk made and the module's among them, for the second pass.
    pub(crate) fn into_blocks(self) -> (Blocks, BlockId) {
        (self.blocks, self.module)
    }

    /// Returns the block the walk is in, CPython's `st_cur`: the last entered, or the
    /// module.
    pub(crate) fn current(&self) -> BlockId {
        self.stack.last().copied().unwrap_or(self.module)
    }

    /// Makes a block of `kind` named `name`, starting at `start`, inside the current one,
    /// without entering it, CPython's `ste_new`. A block inside a function-like or a
    /// nested block is nested.
    pub(crate) fn new_block(&mut self, name: &str, kind: TableKind, start: u32) -> BlockId {
        let parent = &self.blocks[self.current()];
        let mut block = Block::new(kind, name.to_owned(), Some(start));
        block.nested = parent.nested || parent.kind.is_function_like();
        self.blocks.push(block)
    }

    /// Makes a block of `kind` named `name` inside the current one and enters it, as
    /// CPython's `symtable_enter_block` does. An annotation, type alias or type variable
    /// block reads its implicit parameter `.format`.
    pub(crate) fn enter_block(&mut self, name: &str, kind: TableKind, start: u32) -> BlockId {
        let id = self.new_block(name, kind, start);
        self.enter_existing_block(id, true);
        if matches!(
            kind,
            TableKind::Annotation | TableKind::TypeAlias | TableKind::TypeVariable
        ) {
            self.implicit(".format", Flags::DEF_PARAM);
            self.implicit(".format", Flags::USE);
        }
        id
    }

    /// Enters the block `id` again, or for the first time, as CPython's
    /// `symtable_enter_existing_block` does: it takes the depth of the comprehension
    /// iterable the walk is in and, but in a class, the names to mangle. Under `from
    /// __future__ import annotations` an annotation block is never added to its parent's
    /// children, as CPython compiles annotations to strings then.
    pub(crate) fn enter_existing_block(&mut self, id: BlockId, add_to_children: bool) {
        let parent = self.current();
        let comp_iter_expr = self.blocks[parent].comp_iter_expr;
        let mangled_names = self.blocks[parent].mangled_names.clone();
        self.stack.push(id);
        let block = &mut self.blocks[id];
        block.comp_iter_expr = comp_iter_expr;
        if mangled_names.is_some() && block.kind != TableKind::Class {
            block.mangled_names = mangled_names;
        }
        if self.future.annotations && block.kind == TableKind::Annotation {
            return;
        }
        if add_to_children {
            self.blocks[parent].children.push(id);
        }
    }

    /// Leaves the current block for the one around it; the walk never leaves the module.
    pub(crate) fn exit_block(&mut self) {
        self.stack.pop();
    }

    /// Returns `name` as the block `id` holds it, CPython's `_Py_MaybeMangle`: mangled for
    /// the class around the walk, but in a block that mangles only its type parameters.
    pub(crate) fn maybe_mangle<'name>(&self, id: BlockId, name: &'name str) -> Cow<'name, str> {
        if let Some(names) = &self.blocks[id].mangled_names
            && !names.contains(name)
        {
            return Cow::Borrowed(name);
        }
        match &self.private {
            Some(class_name) => mangle(class_name, name),
            None => Cow::Borrowed(name),
        }
    }

    /// Returns the flags the current block records of `name`, mangled, CPython's
    /// `symtable_lookup`; none for a name it does not hold.
    pub(crate) fn lookup(&self, name: &str) -> Flags {
        self.lookup_in(self.current(), name)
    }

    /// Returns the flags the block `id` records of `name`, mangled as that block mangles
    /// it, CPython's `symtable_lookup_entry`.
    pub(crate) fn lookup_in(&self, id: BlockId, name: &str) -> Flags {
        let mangled = self.maybe_mangle(id, name);
        self.blocks[id].flags(&mangled).unwrap_or_default()
    }

    /// Records `flags` of `name` in the current block, as a load when they are `USE` and
    /// as a store otherwise, CPython's `symtable_add_def`.
    pub(crate) fn add_def(
        &mut self,
        name: &str,
        flags: Flags,
        span: Span,
    ) -> Result<(), SyntaxError> {
        let context = if flags == Flags::USE {
            ExprContext::Load
        } else {
            ExprContext::Store
        };
        self.add_def_ctx(name, flags, span, context)
    }

    /// Records `flags` of `name` in the current block, read in `context`, CPython's
    /// `symtable_add_def_ctx`. A binding of `__debug__` is refused; a type parameter joins
    /// the names the block mangles, when it mangles only some.
    pub(crate) fn add_def_ctx(
        &mut self,
        name: &str,
        flags: Flags,
        span: Span,
        context: ExprContext,
    ) -> Result<(), SyntaxError> {
        if flags.intersects(Flags::DEF_BOUND) {
            check_name(name, span, context)?;
        }
        let current = self.current();
        if flags.contains(Flags::DEF_TYPE_PARAM)
            && let Some(names) = &mut self.blocks[current].mangled_names
        {
            names.insert(name.to_owned());
        }
        self.add_def_helper(name, flags, current, span)
    }

    /// Records `flags` of `name`, mangled as the current block mangles it, in the block
    /// `id`, CPython's `symtable_add_def_helper`. A second parameter or type parameter of
    /// the name is refused, and so is an iteration variable of a comprehension that names
    /// a walrus target. A parameter joins the block's parameters, and `global` marks the
    /// name in the module too.
    pub(crate) fn add_def_helper(
        &mut self,
        name: &str,
        flags: Flags,
        id: BlockId,
        span: Span,
    ) -> Result<(), SyntaxError> {
        let mangled = self.maybe_mangle(self.current(), name).into_owned();
        let block = &self.blocks[id];
        let before = block.flags(&mangled).unwrap_or_default();
        if flags.contains(Flags::DEF_PARAM) && before.contains(Flags::DEF_PARAM) {
            return Err(syntax_error(
                format!("duplicate parameter '{name}' in function definition"),
                span,
            ));
        }
        if flags.contains(Flags::DEF_TYPE_PARAM) && before.contains(Flags::DEF_TYPE_PARAM) {
            return Err(syntax_error(
                format!("duplicate type parameter '{name}'"),
                span,
            ));
        }
        let mut recorded = flags;
        if block.comp_iter_target {
            if (before | flags).intersects(Flags::DEF_GLOBAL | Flags::DEF_NONLOCAL) {
                return Err(syntax_error(
                    format!(
                        "comprehension inner loop cannot rebind assignment expression target '{name}'"
                    ),
                    span,
                ));
            }
            recorded |= Flags::DEF_COMP_ITER;
        }
        self.record(id, &mangled, recorded);
        Ok(())
    }

    /// Joins `flags` to those the block `id` records of `name`, which is as the block holds
    /// it: a parameter joins the block's parameters, and `global` marks the name in the
    /// module too.
    pub(crate) fn record(&mut self, id: BlockId, name: &str, flags: Flags) {
        let block = &mut self.blocks[id];
        let joined = block.flags(name).unwrap_or_default() | flags;
        block.set_flags(name, joined);
        if flags.contains(Flags::DEF_PARAM) {
            block.parameters.push(name.to_owned());
        } else if flags.contains(Flags::DEF_GLOBAL) {
            let module = &mut self.blocks[self.module];
            let marked = module.flags(name).unwrap_or_default() | flags;
            module.set_flags(name, marked);
        }
    }

    /// Records `flags` of the implicit name `name` in the current block. CPython adds one
    /// with `symtable_add_def`, but nothing there can refuse it: no implicit name is
    /// `__debug__` or mangled, none is a parameter twice, and none is added while the walk
    /// is in the target of a comprehension's `for`.
    pub(crate) fn implicit(&mut self, name: &str, flags: Flags) {
        self.record(self.current(), name, flags);
    }

    /// Records a `global` or `nonlocal` declaration of `name` in the current block, at
    /// `span`, CPython's `symtable_record_directive`.
    pub(crate) fn record_directive(&mut self, name: &str, span: Span) {
        let current = self.current();
        let name = self.maybe_mangle(current, name).into_owned();
        self.blocks[current]
            .directives
            .push(Directive { name, span });
    }
}

/// Returns the identifier of a name expression, which the grammar gives as the target of a
/// walrus and the name of a `type` statement; another expression has none.
fn name_of(expression: &ast::Expr) -> &str {
    match expression {
        ast::Expr::Name(name) => &name.id,
        _ => "",
    }
}

/// Refuses a store or a deletion of `__debug__`, CPython's `check_name`.
fn check_name(name: &str, span: Span, context: ExprContext) -> Result<(), SyntaxError> {
    match (name, context) {
        ("__debug__", ExprContext::Store) => Err(syntax_error("cannot assign to __debug__", span)),
        ("__debug__", ExprContext::Del) => Err(syntax_error("cannot delete __debug__", span)),
        _ => Ok(()),
    }
}

/// Returns a `SyntaxError` with `message` at `span`.
fn syntax_error(message: impl Into<String>, span: Span) -> SyntaxError {
    SyntaxError::new(ErrorClass::SyntaxError, message.into(), span)
}
