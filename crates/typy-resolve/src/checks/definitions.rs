//! Definitions, as CPython's code generator compiles them: a `def` with its decorators,
//! defaults, type parameters, annotations and body; a `class` with its body before its
//! bases; a `type` statement; and the type parameters of a generic one.

use typy_parser::SyntaxError;
use typy_parser::ast;

use super::frames::Frame;
use super::{Checker, Unit, UnitKind, docstrings, refusal};
use crate::tree::Function;

impl<'tree> Checker<'tree> {
    /// Walks a `def` or an `async def`, as CPython's `codegen_function` does: decorators,
    /// defaults and keyword defaults, then its type parameter scope, its annotations and
    /// its body, each a code unit of its own.
    pub(super) fn visit_function(&mut self, function: &Function<'tree>) -> Result<(), SyntaxError> {
        self.visit_exprs(function.decorators)?;
        self.visit_defaults(function.args)?;
        self.in_generic(function.type_params, |checker| {
            checker.visit_annotations(function)?;
            let block = checker.blocks.of_node(function.key);
            let unit = Unit {
                generator: block.generator,
                coroutine: block.coroutine,
                ..Unit::new(if function.is_async {
                    UnitKind::AsyncFunction
                } else {
                    UnitKind::Function
                })
            };
            checker.in_unit(unit, |checker| checker.visit_function_body(function.body))
        })
    }

    /// Walks the body of a function, as CPython's `codegen_emit_function_body` does: its
    /// docstring, then its statements, inside a block when it is a generator or a
    /// coroutine.
    fn visit_function_body(&mut self, body: &'tree [ast::Stmt]) -> Result<(), SyntaxError> {
        let statements = docstrings::check_docstring(body)?;
        let unit = self.unit();
        if unit.generator || unit.coroutine {
            return self.in_frame(Frame::StopIteration, None, |checker| {
                checker.visit_body(statements)
            });
        }
        self.visit_body(statements)
    }

    /// Walks the defaults of a function or a lambda, positional, then keyword-only.
    pub(super) fn visit_defaults(
        &mut self,
        args: &'tree ast::Arguments,
    ) -> Result<(), SyntaxError> {
        self.visit_exprs(&args.defaults)?;
        args.kw_defaults
            .iter()
            .flatten()
            .try_for_each(|default| self.visit_expr(default))
    }

    /// Walks the annotations of a function in its annotation scope, unless annotations are
    /// strings: those of its parameters, in CPython's order, a starred one by its value,
    /// then its return.
    fn visit_annotations(&mut self, function: &Function<'tree>) -> Result<(), SyntaxError> {
        if self.future_annotations {
            return Ok(());
        }
        let args = function.args;
        let parameters = args
            .posonlyargs
            .iter()
            .chain(&args.args)
            .chain(args.vararg.as_deref())
            .chain(&args.kwonlyargs)
            .chain(args.kwarg.as_deref());
        self.in_unit(Unit::new(UnitKind::Annotations), |checker| {
            for annotation in parameters.filter_map(|parameter| parameter.annotation.as_deref()) {
                checker.visit_starred_value(annotation)?;
            }
            checker.visit_optional(function.returns)
        })
    }

    /// Walks a class, as CPython's `codegen_class` does: its decorators, its type
    /// parameter scope, its body in a unit of its own, then its bases and keywords.
    pub(super) fn visit_class(
        &mut self,
        class: &'tree ast::StmtClassDef,
    ) -> Result<(), SyntaxError> {
        self.visit_exprs(&class.decorator_list)?;
        self.in_generic(&class.type_params, |checker| {
            checker.in_unit(Unit::new(UnitKind::Class), |checker| {
                checker.visit_scope_body(&class.body)
            })?;
            checker.visit_call_arguments(&class.bases, &class.keywords)
        })
    }

    /// Walks a `type` statement: its type parameter scope, then its value in a scope of
    /// its own.
    pub(super) fn visit_type_alias(
        &mut self,
        alias: &'tree ast::StmtTypeAlias,
    ) -> Result<(), SyntaxError> {
        self.in_generic(&alias.type_params, |checker| {
            checker.in_annotations(&alias.value)
        })
    }

    /// Runs `walk` inside the type parameter scope of a generic definition, after its
    /// type parameters, or alone when there are none.
    fn in_generic(
        &mut self,
        type_params: &'tree [ast::TypeParam],
        walk: impl FnOnce(&mut Self) -> Result<(), SyntaxError>,
    ) -> Result<(), SyntaxError> {
        if type_params.is_empty() {
            return walk(self);
        }
        self.in_unit(Unit::new(UnitKind::Annotations), |checker| {
            checker.visit_type_params(type_params)?;
            walk(checker)
        })
    }

    /// Walks type parameters, as CPython's `codegen_type_params` does: each bound and
    /// default in a scope of its own, a starred default of a `TypeVarTuple` by its value.
    /// A parameter without a default after one with a default is refused, a `TypeVar`
    /// once its bound is walked.
    fn visit_type_params(
        &mut self,
        type_params: &'tree [ast::TypeParam],
    ) -> Result<(), SyntaxError> {
        let mut seen_default = false;
        for parameter in type_params {
            let (name, default) = match parameter {
                ast::TypeParam::TypeVar(variable) => {
                    if let Some(bound) = &variable.bound {
                        self.in_annotations(bound)?;
                    }
                    (&variable.name, variable.default_value.as_deref())
                }
                ast::TypeParam::TypeVarTuple(tuple) => {
                    (&tuple.name, tuple.default_value.as_deref())
                }
                ast::TypeParam::ParamSpec(specification) => {
                    (&specification.name, specification.default_value.as_deref())
                }
            };
            match default {
                Some(default) => {
                    let starred = matches!(parameter, ast::TypeParam::TypeVarTuple(_));
                    self.in_unit(Unit::new(UnitKind::Annotations), |checker| {
                        if starred {
                            checker.visit_starred_value(default)
                        } else {
                            checker.visit_expr(default)
                        }
                    })?;
                    seen_default = true;
                }
                None if seen_default => {
                    return Err(refusal(
                        format!(
                            "non-default type parameter '{name}' follows default type parameter"
                        ),
                        Some(parameter.span()),
                    ));
                }
                None => {}
            }
        }
        Ok(())
    }

    /// Walks `expression` in an annotation scope of its own.
    fn in_annotations(&mut self, expression: &'tree ast::Expr) -> Result<(), SyntaxError> {
        self.in_unit(Unit::new(UnitKind::Annotations), |checker| {
            checker.visit_expr(expression)
        })
    }
}
