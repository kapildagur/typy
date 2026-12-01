//! Comprehensions and generator expressions, each a block of its own, and the scope a
//! walrus inside one binds in, as CPython's first pass walks them.

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast;

use super::{Visitor, syntax_error};
use crate::table::{BlockId, Comprehension, Flags, TableKind};

/// The parts of a comprehension or a generator expression the first pass walks.
pub(crate) struct Comprehended<'tree> {
    kind: Comprehension,
    generators: &'tree [ast::Comprehension],
    element: &'tree ast::Expr,
    value: Option<&'tree ast::Expr>,
    span: Span,
}

impl<'tree> Comprehended<'tree> {
    pub(crate) fn generator(expression: &'tree ast::ExprGeneratorExp, span: Span) -> Self {
        Self::of(
            Comprehension::Generator,
            &expression.generators,
            &expression.elt,
            None,
            span,
        )
    }

    pub(crate) fn list(expression: &'tree ast::ExprListComp, span: Span) -> Self {
        Self::of(
            Comprehension::List,
            &expression.generators,
            &expression.elt,
            None,
            span,
        )
    }

    pub(crate) fn set(expression: &'tree ast::ExprSetComp, span: Span) -> Self {
        Self::of(
            Comprehension::Set,
            &expression.generators,
            &expression.elt,
            None,
            span,
        )
    }

    /// A dict comprehension: its key is the element, walked after its value.
    pub(crate) fn dict(expression: &'tree ast::ExprDictComp, span: Span) -> Self {
        let value = expression.value.as_deref();
        Self::of(
            Comprehension::Dict,
            &expression.generators,
            &expression.key,
            value,
            span,
        )
    }

    const fn of(
        kind: Comprehension,
        generators: &'tree [ast::Comprehension],
        element: &'tree ast::Expr,
        value: Option<&'tree ast::Expr>,
        span: Span,
    ) -> Self {
        Self {
            kind,
            generators,
            element,
            value,
            span,
        }
    }
}

impl Visitor {
    /// Binds the target `name` of a walrus in a comprehension in the nearest block around
    /// it that is no comprehension, passing over annotation scopes, as CPython's
    /// `symtable_extend_namedexpr_scope` does: as a local in a function, and a global in
    /// the module. It is refused where it names an iteration variable, and in a class or a
    /// type scope.
    pub(crate) fn extend_named_scope(&mut self, name: &str, span: Span) -> Result<(), SyntaxError> {
        let entered: Vec<BlockId> = self.entered().rev().collect();
        for id in entered {
            let block = &self.blocks[id];
            if block.comprehension.is_some() {
                let flags = self.lookup_in(id, name);
                if flags.contains(Flags::DEF_COMP_ITER | Flags::DEF_LOCAL) {
                    return Err(syntax_error(
                        format!(
                            "assignment expression cannot rebind comprehension iteration variable '{name}'"
                        ),
                        span,
                    ));
                }
                continue;
            }
            let refused = match block.kind {
                TableKind::Function => {
                    let flag = if self.lookup_in(id, name).contains(Flags::DEF_GLOBAL) {
                        Flags::DEF_GLOBAL
                    } else {
                        Flags::DEF_NONLOCAL
                    };
                    self.add_def(name, flag, span)?;
                    self.record_directive(name, span);
                    return self.add_def_helper(name, Flags::DEF_LOCAL, id, span);
                }
                TableKind::Class => "in a class body",
                TableKind::TypeParameters => "within the definition of a generic",
                TableKind::TypeAlias => "in a type alias",
                TableKind::TypeVariable => "in a TypeVar bound",
                // An annotation scope is passed over; the module is no entered block.
                _ => continue,
            };
            return Err(syntax_error(
                format!("assignment expression within a comprehension cannot be used {refused}"),
                span,
            ));
        }
        self.add_def(name, Flags::DEF_GLOBAL, span)?;
        self.record_directive(name, span);
        self.add_def_helper(name, Flags::DEF_GLOBAL, self.module(), span)
    }

    /// Walks a comprehension or a generator expression, as CPython's
    /// `symtable_handle_comprehension` does: its first iterable in the block around it,
    /// then in a block of its own the implicit parameter `.0`, its first target, its first
    /// conditions, the other `for` clauses, its value and its element. An asynchronous
    /// list, set or dict comprehension is refused outside an `async def` and a
    /// comprehension.
    pub(crate) fn visit_comprehension(
        &mut self,
        comprehended: &Comprehended<'_>,
    ) -> Result<(), SyntaxError> {
        // The grammar gives a comprehension one `for` at least.
        let (first, rest) = (&comprehended.generators[0], &comprehended.generators[1..]);
        self.here().comp_iter_expr += 1;
        self.visit_expr(&first.iter)?;
        self.here().comp_iter_expr -= 1;
        let name = match comprehended.kind {
            Comprehension::List => "<listcomp>",
            Comprehension::Set => "<setcomp>",
            Comprehension::Dict => "<dictcomp>",
            Comprehension::Generator => "<genexpr>",
        };
        self.enter_block(name, TableKind::Function, comprehended.span.start());
        let block = self.here();
        block.comprehension = Some(comprehended.kind);
        block.coroutine |= first.is_async != 0;
        self.implicit(".0", Flags::DEF_PARAM);
        self.here().comp_iter_target = true;
        self.visit_expr(&first.target)?;
        self.here().comp_iter_target = false;
        self.visit_exprs(&first.ifs)?;
        for generator in rest {
            self.here().comp_iter_target = true;
            self.visit_expr(&generator.target)?;
            self.here().comp_iter_target = false;
            self.here().comp_iter_expr += 1;
            self.visit_expr(&generator.iter)?;
            self.here().comp_iter_expr -= 1;
            self.visit_exprs(&generator.ifs)?;
            self.here().coroutine |= generator.is_async != 0;
        }
        self.visit_optional(comprehended.value)?;
        self.visit_expr(comprehended.element)?;
        let is_generator = comprehended.kind == Comprehension::Generator;
        let block = self.here();
        block.generator = is_generator;
        let is_async = block.coroutine && !is_generator;
        self.exit_block();
        if is_async {
            let around = self.here();
            let async_def = around.kind == TableKind::Function && around.coroutine;
            if !async_def && around.comprehension.is_none() {
                return Err(syntax_error(
                    "asynchronous comprehension outside of an asynchronous function",
                    comprehended.span,
                ));
            }
            around.coroutine = true;
        }
        Ok(())
    }
}
