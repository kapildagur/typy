//! Statements, as CPython's `symtable_visit_stmt` walks them, with the helpers it calls
//! for imports, `global`, `nonlocal`, handlers, `with` items and match cases.

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast;

use super::definitions::Function;
use super::{Visitor, syntax_error};
use crate::table::{Flags, TableKind};

/// Whether a declaration is `global` or `nonlocal`, and the messages CPython refuses it
/// with after the name's parameter, use, annotation or assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Declaration {
    Global,
    Nonlocal,
}

impl Declaration {
    const fn flag(self) -> Flags {
        match self {
            Self::Global => Flags::DEF_GLOBAL,
            Self::Nonlocal => Flags::DEF_NONLOCAL,
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Global => "global",
            Self::Nonlocal => "nonlocal",
        }
    }
}

impl Visitor {
    /// Walks the statements of a body in order.
    pub(crate) fn visit_body(&mut self, body: &[ast::Stmt]) -> Result<(), SyntaxError> {
        body.iter()
            .try_for_each(|statement| self.visit_stmt(statement))
    }

    /// Walks `statement` as CPython's `symtable_visit_stmt` does.
    pub(crate) fn visit_stmt(&mut self, statement: &ast::Stmt) -> Result<(), SyntaxError> {
        match statement {
            ast::Stmt::FunctionDef(function) => {
                self.visit_function(&Function::from(function.as_ref()))?;
            }
            ast::Stmt::AsyncFunctionDef(function) => {
                self.visit_function(&Function::from(function.as_ref()))?;
            }
            ast::Stmt::ClassDef(class) => self.visit_class(class)?,
            ast::Stmt::TypeAlias(alias) => self.visit_type_alias(alias)?,
            ast::Stmt::AnnAssign(assignment) => self.visit_annotated_assignment(assignment)?,
            ast::Stmt::Return(statement) => self.visit_optional(statement.value.as_deref())?,
            ast::Stmt::Delete(statement) => self.visit_exprs(&statement.targets)?,
            ast::Stmt::Assign(statement) => {
                self.visit_exprs(&statement.targets)?;
                self.visit_expr(&statement.value)?;
            }
            ast::Stmt::AugAssign(statement) => {
                self.visit_expr(&statement.target)?;
                self.visit_expr(&statement.value)?;
            }
            ast::Stmt::For(statement) => {
                self.visit_loop(
                    &statement.target,
                    &statement.iter,
                    &statement.body,
                    &statement.orelse,
                )?;
            }
            ast::Stmt::AsyncFor(statement) => {
                self.raise_if_not_coroutine("'async for' outside async function", statement.span)?;
                self.visit_loop(
                    &statement.target,
                    &statement.iter,
                    &statement.body,
                    &statement.orelse,
                )?;
            }
            ast::Stmt::While(statement) => {
                self.visit_branch(&statement.test, &statement.body, &statement.orelse)?;
            }
            ast::Stmt::If(statement) => {
                self.visit_branch(&statement.test, &statement.body, &statement.orelse)?;
            }
            ast::Stmt::Match(statement) => {
                self.visit_expr(&statement.subject)?;
                self.in_conditional(false, |visitor| {
                    statement
                        .cases
                        .iter()
                        .try_for_each(|case| visitor.visit_match_case(case))
                })?;
            }
            ast::Stmt::Raise(statement) => self.visit_raise(statement)?,
            ast::Stmt::Try(statement) => {
                self.visit_try(
                    &statement.body,
                    &statement.handlers,
                    &statement.orelse,
                    &statement.finalbody,
                )?;
            }
            ast::Stmt::TryStar(statement) => {
                self.visit_try(
                    &statement.body,
                    &statement.handlers,
                    &statement.orelse,
                    &statement.finalbody,
                )?;
            }
            ast::Stmt::Assert(statement) => {
                self.visit_expr(&statement.test)?;
                self.visit_optional(statement.msg.as_deref())?;
            }
            ast::Stmt::Import(statement) => self.visit_import(statement)?,
            ast::Stmt::ImportFrom(statement) => self.visit_import_from(statement)?,
            ast::Stmt::Global(statement) => {
                self.visit_declaration(&statement.names, statement.span, Declaration::Global)?;
            }
            ast::Stmt::Nonlocal(statement) => {
                self.visit_declaration(&statement.names, statement.span, Declaration::Nonlocal)?;
            }
            ast::Stmt::Expr(statement) => self.visit_expr(&statement.value)?,
            ast::Stmt::Pass(_) | ast::Stmt::Break(_) | ast::Stmt::Continue(_) => {}
            ast::Stmt::With(statement) => self.visit_with(&statement.items, &statement.body)?,
            ast::Stmt::AsyncWith(statement) => {
                self.raise_if_not_coroutine("'async with' outside async function", statement.span)?;
                self.visit_with(&statement.items, &statement.body)?;
            }
        }
        Ok(())
    }

    /// Walks an `if` or a `while`: its test, then its body and its `else` as statements
    /// that may not run.
    fn visit_branch(
        &mut self,
        test: &ast::Expr,
        body: &[ast::Stmt],
        orelse: &[ast::Stmt],
    ) -> Result<(), SyntaxError> {
        self.visit_expr(test)?;
        self.in_conditional(false, |visitor| {
            visitor.visit_body(body)?;
            visitor.visit_body(orelse)
        })
    }

    /// Walks `raise`: its exception, and its cause when it has an exception.
    fn visit_raise(&mut self, statement: &ast::StmtRaise) -> Result<(), SyntaxError> {
        if let Some(exception) = &statement.exc {
            self.visit_expr(exception)?;
            self.visit_optional(statement.cause.as_deref())?;
        }
        Ok(())
    }

    /// Walks `import`, refusing a lazy one where CPython refuses it.
    fn visit_import(&mut self, statement: &ast::StmtImport) -> Result<(), SyntaxError> {
        if statement.is_lazy == Some(1) {
            self.check_lazy_import_context("import", statement.span)?;
        }
        statement
            .names
            .iter()
            .try_for_each(|alias| self.visit_alias(alias))
    }

    /// Walks a `for` or an `async for`: its target, its iterable, then its body and its
    /// `else` as statements that may not run.
    fn visit_loop(
        &mut self,
        target: &ast::Expr,
        iterable: &ast::Expr,
        body: &[ast::Stmt],
        orelse: &[ast::Stmt],
    ) -> Result<(), SyntaxError> {
        self.visit_expr(target)?;
        self.visit_expr(iterable)?;
        self.in_conditional(false, |visitor| {
            visitor.visit_body(body)?;
            visitor.visit_body(orelse)
        })
    }

    /// Walks a `try` or a `try`-`except*`: its body, its handlers, its `else` and its
    /// `finally`, all in a `try` that may not run.
    fn visit_try(
        &mut self,
        body: &[ast::Stmt],
        handlers: &[ast::ExceptHandler],
        orelse: &[ast::Stmt],
        finalbody: &[ast::Stmt],
    ) -> Result<(), SyntaxError> {
        self.in_conditional(true, |visitor| {
            visitor.visit_body(body)?;
            handlers
                .iter()
                .try_for_each(|handler| visitor.visit_handler(handler))?;
            visitor.visit_body(orelse)?;
            visitor.visit_body(finalbody)
        })
    }

    /// Walks a `with` or an `async with`: each item's context, then its target, then the
    /// body, all as statements that may not run.
    fn visit_with(
        &mut self,
        items: &[ast::Withitem],
        body: &[ast::Stmt],
    ) -> Result<(), SyntaxError> {
        self.in_conditional(false, |visitor| {
            for item in items {
                visitor.visit_expr(&item.context_expr)?;
                visitor.visit_optional(item.optional_vars.as_deref())?;
            }
            visitor.visit_body(body)
        })
    }

    /// Walks an exception handler: its type, its name, which it binds, and its body.
    fn visit_handler(&mut self, handler: &ast::ExceptHandler) -> Result<(), SyntaxError> {
        self.visit_optional(handler.r#type.as_deref())?;
        if let Some(name) = &handler.name {
            self.add_def(name, Flags::DEF_LOCAL, handler.span)?;
        }
        self.visit_body(&handler.body)
    }

    /// Walks a match case: its pattern, its guard and its body.
    fn visit_match_case(&mut self, case: &ast::MatchCase) -> Result<(), SyntaxError> {
        self.visit_pattern(&case.pattern)?;
        self.visit_optional(case.guard.as_deref())?;
        self.visit_body(&case.body)
    }

    /// Refuses `async for` or `async with`, `message`, outside a coroutine.
    fn raise_if_not_coroutine(&mut self, message: &str, span: Span) -> Result<(), SyntaxError> {
        if self.here().coroutine {
            return Ok(());
        }
        Err(syntax_error(message, span))
    }

    /// Walks `from ... import`, refusing a lazy one where CPython refuses it, and a
    /// `from __future__` import that does not open the module.
    fn visit_import_from(&mut self, statement: &ast::StmtImportFrom) -> Result<(), SyntaxError> {
        if statement.is_lazy == Some(1) {
            self.check_lazy_import_context("from ... import", statement.span)?;
            if statement.names.iter().any(|alias| alias.name == "*") {
                return Err(syntax_error(
                    "lazy from ... import * is not allowed",
                    statement.span,
                ));
            }
        }
        statement
            .names
            .iter()
            .try_for_each(|alias| self.visit_alias(alias))?;
        // CPython compares lines and columns: a later line, or the same line further on.
        // The statements of a module do not overlap, so that is a statement that starts
        // after the last future import that opens the module ends.
        let late = self
            .future
            .location
            .is_none_or(|location| statement.span.start() > location.end());
        if statement.level == Some(0) && statement.module.as_deref() == Some("__future__") && late {
            return Err(syntax_error(
                "from __future__ imports must occur at the beginning of the file",
                statement.span,
            ));
        }
        Ok(())
    }

    /// Refuses a lazy import, `import` or `from ... import` by `kind`, in a `try`
    /// statement, a function or a class, CPython's `check_lazy_import_context`.
    fn check_lazy_import_context(&mut self, kind: &str, span: Span) -> Result<(), SyntaxError> {
        let block = self.here();
        let place = if block.in_try {
            "try/except blocks"
        } else if block.kind == TableKind::Function {
            "functions"
        } else if block.kind == TableKind::Class {
            "classes"
        } else {
            return Ok(());
        };
        Err(syntax_error(
            format!("lazy {kind} not allowed inside {place}"),
            span,
        ))
    }

    /// Records the name an import binds: the first part of a dotted name, or the name
    /// after `as`. `*` binds nothing, and is refused outside the module.
    fn visit_alias(&mut self, alias: &ast::Alias) -> Result<(), SyntaxError> {
        let name = alias.asname.as_deref().unwrap_or(&alias.name);
        if name != "*" {
            let bound = name.split_once('.').map_or(name, |(first, _)| first);
            return self.add_def(bound, Flags::DEF_IMPORT, alias.span);
        }
        if self.here().kind == TableKind::Module {
            return Ok(());
        }
        Err(syntax_error(
            "import * only allowed at module level",
            alias.span,
        ))
    }

    /// Records a `global` or `nonlocal` declaration of each name, refusing a name the block
    /// already has as a parameter, a use, an annotation or an assignment, in that order of
    /// precedence, at the statement.
    fn visit_declaration(
        &mut self,
        names: &[String],
        span: Span,
        declaration: Declaration,
    ) -> Result<(), SyntaxError> {
        for name in names {
            let before = self.lookup(name);
            let word = declaration.word();
            let refused = if before.contains(Flags::DEF_PARAM) {
                Some(format!("name '{name}' is parameter and {word}"))
            } else if before.contains(Flags::USE) {
                Some(format!("name '{name}' is used prior to {word} declaration"))
            } else if before.contains(Flags::DEF_ANNOT) {
                Some(format!("annotated name '{name}' can't be {word}"))
            } else if before.contains(Flags::DEF_LOCAL) {
                Some(format!(
                    "name '{name}' is assigned to before {word} declaration"
                ))
            } else {
                None
            };
            if let Some(message) = refused {
                return Err(syntax_error(message, span));
            }
            // CPython records the declaration with `symtable_add_def`, whose checks never
            // refuse it: a declaration binds no parameter, `check_name` looks only at
            // bindings, and no statement is in the target of a comprehension's `for`.
            let current = self.current();
            let mangled = self.maybe_mangle(current, name).into_owned();
            self.record(current, &mangled, declaration.flag());
            self.record_directive(name, span);
        }
        Ok(())
    }
}
