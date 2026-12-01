//! Definitions: functions, classes and type aliases, with their parameters, their
//! annotation scopes and their type parameter scopes, as CPython's first pass walks them.

use std::collections::HashSet;

use typy_lexer::Span;
use typy_parser::SyntaxError;
use typy_parser::ast;

use super::expressions::check_keywords;
use super::{Visitor, name_of, syntax_error};
use crate::table::{Flags, TableKind};

/// A `def` or an `async def`, read alike.
pub(crate) struct Function<'tree> {
    name: &'tree str,
    args: &'tree ast::Arguments,
    body: &'tree [ast::Stmt],
    decorators: &'tree [ast::Expr],
    returns: Option<&'tree ast::Expr>,
    type_params: &'tree [ast::TypeParam],
    span: Span,
    is_async: bool,
}

impl<'tree> From<&'tree ast::StmtFunctionDef> for Function<'tree> {
    fn from(function: &'tree ast::StmtFunctionDef) -> Self {
        Self {
            name: &function.name,
            args: &function.args,
            body: &function.body,
            decorators: &function.decorator_list,
            returns: function.returns.as_deref(),
            type_params: &function.type_params,
            span: function.span,
            is_async: false,
        }
    }
}

impl<'tree> From<&'tree ast::StmtAsyncFunctionDef> for Function<'tree> {
    fn from(function: &'tree ast::StmtAsyncFunctionDef) -> Self {
        Self {
            name: &function.name,
            args: &function.args,
            body: &function.body,
            decorators: &function.decorator_list,
            returns: function.returns.as_deref(),
            type_params: &function.type_params,
            span: function.span,
            is_async: true,
        }
    }
}

/// What a type parameter scope is the scope of, which decides its implicit names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Generic {
    /// A generic function, which reads `.defaults`, and `.kwdefaults` when a keyword-only
    /// parameter has a default.
    Function { keyword_defaults: bool },
    /// A generic class, which keeps `.type_params` and `.generic_base`.
    Class,
    /// A generic `type` statement.
    TypeAlias,
}

impl Visitor {
    /// Walks a function: its name, its defaults, its decorators, its type parameter scope,
    /// its annotation scope, then its own block with its parameters and its body.
    pub(crate) fn visit_function(&mut self, function: &Function<'_>) -> Result<(), SyntaxError> {
        self.add_def(function.name, Flags::DEF_LOCAL, function.span)?;
        self.visit_exprs(&function.args.defaults)?;
        self.visit_optional_exprs(&function.args.kw_defaults)?;
        self.visit_exprs(function.decorators)?;
        let generic = !function.type_params.is_empty();
        if generic {
            let keyword_defaults = function.args.kw_defaults.iter().any(Option::is_some);
            self.enter_type_param_block(
                function.name,
                Generic::Function { keyword_defaults },
                function.span,
            );
            self.visit_type_params(function.type_params)?;
        }
        // CPython makes the function's block before its annotation scope, and enters it
        // after.
        let block = self.new_block(function.name, TableKind::Function, function.span.start());
        self.visit_annotations(function)?;
        self.enter_existing_block(block, true);
        if function.is_async {
            self.here().coroutine = true;
        }
        self.visit_arguments(function.args)?;
        self.visit_body(function.body)?;
        self.exit_block();
        if generic {
            self.exit_block();
        }
        Ok(())
    }

    /// Walks the annotation scope of a function, `__annotate__`, which every function has:
    /// the annotations of its parameters, in CPython's order, and of its return. In a
    /// class, or in a block that can see one, the scope can see the class.
    fn visit_annotations(&mut self, function: &Function<'_>) -> Result<(), SyntaxError> {
        let around = self.here();
        let sees_class = around.can_see_class_scope || around.kind == TableKind::Class;
        self.enter_block("__annotate__", TableKind::Annotation, function.span.start());
        if sees_class {
            self.here().can_see_class_scope = true;
            self.implicit("__classdict__", Flags::USE);
        }
        let args = function.args;
        let annotated = args
            .posonlyargs
            .iter()
            .chain(&args.args)
            .chain(args.vararg.as_deref())
            .chain(args.kwarg.as_deref())
            .chain(&args.kwonlyargs);
        for argument in annotated {
            self.visit_optional(argument.annotation.as_deref())?;
        }
        self.visit_optional(function.returns)?;
        self.exit_block();
        Ok(())
    }

    /// Records the parameters of a function or a lambda, in CPython's order:
    /// positional-only, positional, keyword-only, then `*args` and `**kwargs`.
    pub(crate) fn visit_arguments(&mut self, args: &ast::Arguments) -> Result<(), SyntaxError> {
        let parameters = args
            .posonlyargs
            .iter()
            .chain(&args.args)
            .chain(&args.kwonlyargs)
            .chain(args.vararg.as_deref())
            .chain(args.kwarg.as_deref());
        for parameter in parameters {
            self.add_def(&parameter.arg, Flags::DEF_PARAM, parameter.span)?;
        }
        Ok(())
    }

    /// Walks a class: its name, its decorators, its type parameter scope, its bases and
    /// keywords, then its body, in which its names are mangled.
    pub(crate) fn visit_class(&mut self, class: &ast::StmtClassDef) -> Result<(), SyntaxError> {
        self.add_def(&class.name, Flags::DEF_LOCAL, class.span)?;
        self.visit_exprs(&class.decorator_list)?;
        let private = self.private.clone();
        let generic = !class.type_params.is_empty();
        if generic {
            self.enter_type_param_block(&class.name, Generic::Class, class.span);
            self.private = Some(class.name.clone());
            self.here().mangled_names = Some(HashSet::default());
            self.visit_type_params(&class.type_params)?;
        }
        self.visit_exprs(&class.bases)?;
        check_keywords(&class.keywords)?;
        for keyword in &class.keywords {
            self.visit_expr(&keyword.value)?;
        }
        self.enter_block(&class.name, TableKind::Class, class.span.start());
        self.private = Some(class.name.clone());
        if generic {
            self.implicit("__type_params__", Flags::DEF_LOCAL);
            self.implicit(".type_params", Flags::USE);
        }
        self.visit_body(&class.body)?;
        self.exit_block();
        if generic {
            self.exit_block();
        }
        self.private = private;
        Ok(())
    }

    /// Walks a `type` statement: its name, its type parameter scope, and its value in a
    /// block of its own, which can see a class it is in.
    pub(crate) fn visit_type_alias(
        &mut self,
        alias: &ast::StmtTypeAlias,
    ) -> Result<(), SyntaxError> {
        self.visit_expr(&alias.name)?;
        let name = name_of(&alias.name);
        let in_class = self.here().kind == TableKind::Class;
        let generic = !alias.type_params.is_empty();
        if generic {
            self.enter_type_param_block(name, Generic::TypeAlias, alias.span);
            self.visit_type_params(&alias.type_params)?;
        }
        self.enter_block(name, TableKind::TypeAlias, alias.span.start());
        self.here().can_see_class_scope = in_class;
        if in_class {
            self.implicit("__classdict__", Flags::USE);
        }
        self.visit_expr(&alias.value)?;
        self.exit_block();
        if generic {
            self.exit_block();
        }
        Ok(())
    }

    /// Enters the type parameter scope of a generic definition named `name`, with the
    /// implicit names CPython gives it, as `symtable_enter_type_param_block` does.
    fn enter_type_param_block(&mut self, name: &str, generic: Generic, span: Span) {
        let in_class = self.here().kind == TableKind::Class;
        self.enter_block(name, TableKind::TypeParameters, span.start());
        if in_class {
            self.here().can_see_class_scope = true;
            self.implicit("__classdict__", Flags::USE);
        }
        match generic {
            Generic::Class => {
                for implicit in [".type_params", ".generic_base"] {
                    self.implicit(implicit, Flags::DEF_LOCAL);
                    self.implicit(implicit, Flags::USE);
                }
            }
            Generic::Function { keyword_defaults } => {
                self.implicit(".defaults", Flags::DEF_PARAM);
                if keyword_defaults {
                    self.implicit(".kwdefaults", Flags::DEF_PARAM);
                }
            }
            Generic::TypeAlias => {}
        }
    }

    /// Records each type parameter, and walks its bound, constraints or default.
    fn visit_type_params(&mut self, type_params: &[ast::TypeParam]) -> Result<(), SyntaxError> {
        type_params
            .iter()
            .try_for_each(|parameter| self.visit_type_param(parameter))
    }

    /// Records a type parameter in the type parameter scope, then walks its bound or
    /// constraints and its default, each in a type variable block of its own.
    fn visit_type_param(&mut self, parameter: &ast::TypeParam) -> Result<(), SyntaxError> {
        let span = parameter.span();
        match parameter {
            ast::TypeParam::TypeVar(variable) => {
                self.add_def(
                    &variable.name,
                    Flags::DEF_TYPE_PARAM | Flags::DEF_LOCAL,
                    span,
                )?;
                let bound = variable.bound.as_deref();
                let info = if matches!(bound, Some(ast::Expr::Tuple(_))) {
                    "a TypeVar constraint"
                } else {
                    "a TypeVar bound"
                };
                self.visit_bound_or_default(bound, &variable.name, span, info)?;
                self.visit_bound_or_default(
                    variable.default_value.as_deref(),
                    &variable.name,
                    span,
                    "a TypeVar default",
                )?;
            }
            ast::TypeParam::TypeVarTuple(tuple) => {
                self.add_def(&tuple.name, Flags::DEF_TYPE_PARAM | Flags::DEF_LOCAL, span)?;
                self.visit_bound_or_default(
                    tuple.default_value.as_deref(),
                    &tuple.name,
                    span,
                    "a TypeVarTuple default",
                )?;
            }
            ast::TypeParam::ParamSpec(specification) => {
                self.add_def(
                    &specification.name,
                    Flags::DEF_TYPE_PARAM | Flags::DEF_LOCAL,
                    span,
                )?;
                self.visit_bound_or_default(
                    specification.default_value.as_deref(),
                    &specification.name,
                    span,
                    "a ParamSpec default",
                )?;
            }
        }
        Ok(())
    }

    /// Walks a bound, constraints or default of the type parameter `name` in a type
    /// variable block, which can see a class when its scope can; a type parameter named
    /// `__classdict__` is refused.
    fn visit_bound_or_default(
        &mut self,
        expression: Option<&ast::Expr>,
        name: &str,
        parameter: Span,
        info: &'static str,
    ) -> Result<(), SyntaxError> {
        if name == "__classdict__" {
            return Err(syntax_error(
                "reserved name '__classdict__' cannot be used for type parameter",
                parameter,
            ));
        }
        let Some(expression) = expression else {
            return Ok(());
        };
        let in_class = self.here().can_see_class_scope;
        self.enter_block(name, TableKind::TypeVariable, expression.span().start());
        self.here().can_see_class_scope = in_class;
        if in_class {
            self.implicit("__classdict__", Flags::USE);
        }
        self.here().scope_info = Some(info);
        self.visit_expr(expression)?;
        self.exit_block();
        Ok(())
    }

    /// Walks an annotated assignment: its target, which a simple name binds and
    /// annotates, its annotation in the block's annotation scope, and its value.
    pub(crate) fn visit_annotated_assignment(
        &mut self,
        assignment: &ast::StmtAnnAssign,
    ) -> Result<(), SyntaxError> {
        let simple = assignment.simple != 0;
        if let ast::Expr::Name(target) = &*assignment.target {
            let before = self.lookup(&target.id);
            let in_module = self.current() == self.module();
            if simple && !in_module && before.intersects(Flags::DEF_GLOBAL | Flags::DEF_NONLOCAL) {
                let word = if before.contains(Flags::DEF_GLOBAL) {
                    "global"
                } else {
                    "nonlocal"
                };
                return Err(syntax_error(
                    format!("annotated name '{}' can't be {word}", target.id),
                    assignment.span,
                ));
            }
            if simple {
                self.add_def(&target.id, Flags::DEF_ANNOT | Flags::DEF_LOCAL, target.span)?;
            } else if assignment.value.is_some() {
                self.add_def(&target.id, Flags::DEF_LOCAL, target.span)?;
            }
        } else {
            self.visit_expr(&assignment.target)?;
        }
        self.visit_annotation(&assignment.annotation)?;
        self.visit_optional(assignment.value.as_deref())
    }

    /// Walks the annotation of an annotated assignment in the block's annotation scope,
    /// which the first one makes, as CPython's `symtable_visit_annotation` does. In a
    /// function the annotation is never evaluated, so its names are not recorded. A module,
    /// and a class whose annotation may not run, use `__conditional_annotations__`.
    fn visit_annotation(&mut self, annotation: &ast::Expr) -> Result<(), SyntaxError> {
        let span = annotation.span();
        let block = self.here();
        let unevaluated = block.kind == TableKind::Function;
        let conditional = (block.kind == TableKind::Class && block.in_conditional)
            || block.kind == TableKind::Module;
        if conditional && !block.has_conditional_annotations {
            block.has_conditional_annotations = true;
            self.implicit("__conditional_annotations__", Flags::USE);
        }
        let parent = self.current();
        if let Some(existing) = self.blocks[parent].annotation_scope {
            self.enter_existing_block(existing, false);
        } else {
            let in_class = self.blocks[parent].kind == TableKind::Class;
            let made = self.enter_block("__annotate__", TableKind::Annotation, span.start());
            self.blocks[parent].annotation_scope = Some(made);
            if in_class && !self.future.annotations {
                self.here().can_see_class_scope = true;
                self.blocks[parent].needs_classdict = true;
                self.implicit("__classdict__", Flags::USE);
            }
        }
        self.here().in_unevaluated_annotation = unevaluated;
        let walked = self.visit_expr(annotation);
        self.here().in_unevaluated_annotation = false;
        self.exit_block();
        walked
    }
}
