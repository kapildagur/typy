//! The first pass of the symbol table, CPython's `symtable_visit_*` (ADR-0030): it walks a
//! module in CPython's order and records, block by block, what each name is.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the first pass is run only by the tests so far, which the lint does not count"
    )
)]

#[cfg(test)]
mod tests;

use std::borrow::Cow;

use typy_lexer::Span;
use typy_parser::ast::ExprContext;
use typy_parser::{ErrorClass, SyntaxError};

use crate::mangle::mangle;
use crate::table::{Block, BlockId, Blocks, Directive, Flags, TableKind};

/// The state of the first pass, CPython's `struct symtable`: the blocks made so far, the
/// stack of blocks the walk entered inside the module, the module's block, the class whose
/// names are mangled, and whether `from __future__ import annotations` is in force.
#[derive(Debug)]
pub(crate) struct Visitor {
    pub(crate) blocks: Blocks,
    stack: Vec<BlockId>,
    module: BlockId,
    /// The innermost class around the walk, CPython's `st_private`.
    pub(crate) private: Option<String>,
    future_annotations: bool,
}

impl Visitor {
    /// Returns a visitor in the module's block, named `top` as CPython names it.
    pub(crate) fn new(future_annotations: bool) -> Self {
        let mut blocks = Blocks::default();
        let module = blocks.push(Block::new(TableKind::Module, "top".to_owned(), None));
        Self {
            blocks,
            stack: Vec::new(),
            module,
            private: None,
            future_annotations,
        }
    }

    /// Returns the module's block.
    pub(crate) const fn module(&self) -> BlockId {
        self.module
    }

    /// Returns the block the walk is in, CPython's `st_cur`: the last entered, or the
    /// module.
    pub(crate) fn current(&self) -> BlockId {
        self.stack.last().copied().unwrap_or(self.module)
    }

    /// Makes a block of `kind` named `name` inside the current one and enters it, as
    /// CPython's `symtable_enter_block` does. A block inside a function-like or a nested
    /// block is nested; a function in a class body is a method. An annotation, type alias
    /// or type variable block reads its implicit parameter `.format`.
    pub(crate) fn enter_block(&mut self, name: &str, kind: TableKind, start: u32) -> BlockId {
        let parent = &self.blocks[self.current()];
        let mut block = Block::new(kind, name.to_owned(), Some(start));
        block.nested = parent.nested || parent.kind.is_function_like();
        block.method = parent.kind == TableKind::Class && kind == TableKind::Function;
        let id = self.blocks.push(block);
        self.enter_existing_block(id, true);
        if matches!(
            kind,
            TableKind::Annotation | TableKind::TypeAlias | TableKind::TypeVariable
        ) {
            self.record(id, ".format", Flags::DEF_PARAM);
            self.record(id, ".format", Flags::USE);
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
        if self.future_annotations && block.kind == TableKind::Annotation {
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
        let mut recorded = flags;
        if let Some(before) = block.flags(&mangled) {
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
            recorded |= before;
        }
        if block.comp_iter_target {
            if recorded.intersects(Flags::DEF_GLOBAL | Flags::DEF_NONLOCAL) {
                return Err(syntax_error(
                    format!(
                        "comprehension inner loop cannot rebind assignment expression target '{name}'"
                    ),
                    span,
                ));
            }
            recorded |= Flags::DEF_COMP_ITER;
        }
        let block = &mut self.blocks[id];
        block.set_flags(&mangled, recorded);
        if flags.contains(Flags::DEF_PARAM) {
            block.parameters.push(mangled);
        } else if flags.contains(Flags::DEF_GLOBAL) {
            let module = &mut self.blocks[self.module];
            let marked = module.flags(&mangled).unwrap_or_default() | flags;
            module.set_flags(&mangled, marked);
        }
        Ok(())
    }

    /// Records `flags` of `name`, as the block `id` holds it, joined with those it has; a
    /// parameter joins the block's parameters.
    fn record(&mut self, id: BlockId, name: &str, flags: Flags) {
        let block = &mut self.blocks[id];
        let joined = block.flags(name).unwrap_or_default() | flags;
        block.set_flags(name, joined);
        if flags.contains(Flags::DEF_PARAM) {
            block.parameters.push(name.to_owned());
        }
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
