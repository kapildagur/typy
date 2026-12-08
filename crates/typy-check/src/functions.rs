//! The functions of the module: the signature of each `def` from its annotations, which
//! the first pass reads so a call may come before the `def` it calls, and the `def`
//! statement itself, which binds its name.

mod body;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::ops::Range;

use typy_diagnostics::{Code, Diagnostic, Help};
use typy_parser::ast::{self, ModModule};
use typy_types::{Parameter, ParameterKind, Signature, Type, TypeId};

use crate::annotations;
use crate::planned;
use crate::program::{Checker, Declared};
use crate::variables::fixed_here;

impl Checker<'_> {
    /// Reads the signature of each `def` of the module, in order. Every `def` takes a
    /// place, a refused one too, so the bodies and the calls name them by index.
    pub(crate) fn declare_functions(&mut self, module: &ModModule) {
        for (at, statement) in module.body.iter().enumerate() {
            let ast::Stmt::FunctionDef(def) = statement else {
                continue;
            };
            let span = def.span.start()..def.span.end();
            let signature = match self.defined(&def.name) {
                Some(first) => self.refuse(self.redefined(first, "defined again", span.clone())),
                None => self.signature(def),
            };
            self.functions.push(Declared {
                name: def.name.clone(),
                signature,
                at,
                span,
                reads: BTreeSet::new(),
                calls: BTreeSet::new(),
            });
        }
    }

    /// Checks a `def` statement of the module, which binds its name: a name a statement
    /// before bound as a variable keeps that variable's type. A `def` in a function is a
    /// closure, which a later release plans.
    pub(crate) fn define(&mut self, def: &ast::StmtFunctionDef) {
        if self.scope.is_some() {
            let feature = planned::planned("nested functions are", "0.9", def.span);
            self.diagnostics.push(feature);
            return;
        }
        if let Some(place) = self.place(&def.name) {
            let bound = self.bound(place);
            let message = format!(
                "'{}' is a variable here, and is defined as a function",
                def.name
            );
            let diagnostic = Diagnostic::error(
                Code::TYPE_CHANGED,
                message,
                def.span.start()..def.span.end(),
            );
            let fixed = bound.fixed.clone();
            self.diagnostics.push(fixed_here(diagnostic, fixed));
        }
    }

    /// Returns the index of the module function `name`, when the name is not a local of
    /// the function being checked.
    pub(crate) fn defined(&self, name: &str) -> Option<usize> {
        if self.is_local(name) {
            return None;
        }
        self.functions
            .iter()
            .position(|function| function.name == name)
    }

    /// Returns the index of the module function `name` when its `def` comes before the
    /// statement being checked, so its type is the one the name's first binding fixed.
    pub(crate) fn defined_before(&self, name: &str) -> Option<usize> {
        self.defined(name)
            .filter(|&function| self.functions[function].at < self.statement)
    }

    /// Returns the refusal of the name of the function `function`, whose type its `def`
    /// fixed, `how` bound again at `span`: assigned, annotated or defined again.
    pub(crate) fn redefined(&self, function: usize, how: &str, span: Range<u32>) -> Diagnostic {
        let declared = &self.functions[function];
        let message = format!("'{}' is a function here, and is {how}", declared.name);
        fixed_here(
            Diagnostic::error(Code::TYPE_CHANGED, message, span),
            declared.span.clone(),
        )
    }

    /// Returns the signature of `def`, or none when a part of it is refused: a part a later
    /// release plans, or a parameter or a result without an annotation (`TY2003`).
    fn signature(&mut self, def: &ast::StmtFunctionDef) -> Option<Signature> {
        let arguments = &def.args;
        let planned_parts = [
            (
                def.decorator_list.first().map(ast::Expr::span),
                "decorators are",
                "0.9",
            ),
            (
                def.type_params.first().map(|_| def.span),
                "type parameters are",
                "0.8",
            ),
            (
                arguments.vararg.as_ref().map(|arg| arg.span),
                "*args parameters are",
                "0.6",
            ),
            (
                arguments.kwarg.as_ref().map(|arg| arg.span),
                "**kwargs parameters are",
                "0.6",
            ),
            (
                arguments
                    .defaults
                    .first()
                    .or_else(|| arguments.kw_defaults.iter().flatten().next())
                    .map(ast::Expr::span),
                "default values of parameters are",
                "0.5",
            ),
        ];
        let mut refused = false;
        for (span, feature, release) in planned_parts {
            if let Some(span) = span {
                self.diagnostics
                    .push(planned::planned(feature, release, span));
                refused = true;
            }
        }
        let kinds = [
            (&arguments.posonlyargs, ParameterKind::PositionalOnly),
            (&arguments.args, ParameterKind::PositionalOrKeyword),
            (&arguments.kwonlyargs, ParameterKind::KeywordOnly),
        ];
        let mut parameters = Vec::new();
        for (arguments, kind) in kinds {
            for argument in arguments {
                let missing = format!(
                    "parameter '{}' of {}() has no annotation",
                    argument.arg, def.name
                );
                let ty =
                    self.annotation_type(argument.annotation.as_deref(), argument.span, missing);
                parameters.push(Parameter::new(argument.arg.clone(), kind, ty?, false));
            }
        }
        let returns = self.returns(def)?;
        (!refused).then(|| Signature::new(parameters, returns))
    }

    /// Returns the type of the result `def` declares, or refuses a result without an
    /// annotation, with the annotation when the body returns no value (DIA-05).
    fn returns(&mut self, def: &ast::StmtFunctionDef) -> Option<TypeId> {
        if def.returns.is_some() {
            return self.annotation_type(def.returns.as_deref(), def.span, String::new());
        }
        let message = format!("{}() has no return annotation", def.name);
        let mut diagnostic = Diagnostic::error(
            Code::MISSING_ANNOTATION,
            message,
            def.span.start()..def.span.end(),
        );
        if !returns_a_value(&def.body) {
            diagnostic = diagnostic.with_help(Help::new(
                "it returns no value, so its annotation is '-> None'",
            ));
        }
        self.refuse(diagnostic)
    }

    /// Returns the type `annotation` names, a type a variable can hold, or refuses it: a
    /// missing annotation is `TY2003`, with the message `missing`, at `span`.
    fn annotation_type(
        &mut self,
        annotation: Option<&ast::Expr>,
        span: typy_lexer::Span,
        missing: String,
    ) -> Option<TypeId> {
        let Some(annotation) = annotation else {
            let diagnostic =
                Diagnostic::error(Code::MISSING_ANNOTATION, missing, span.start()..span.end());
            return self.refuse(diagnostic);
        };
        let builtins = self.builtins;
        let read = annotations::read(annotation, &mut self.types, &|class| builtins.class(class));
        let ty = match read {
            Ok(ty) => self.held(ty, annotation.span()),
            Err(part) => return self.refuse(planned::annotation(part)),
        };
        (self.types.get(ty) != &Type::Error).then_some(ty)
    }
}

/// Returns whether a `return` of `body`, or of a branch or a loop in it, gives a value.
fn returns_a_value(body: &[ast::Stmt]) -> bool {
    body.iter().any(|statement| match statement {
        ast::Stmt::Return(ret) => ret.value.is_some(),
        ast::Stmt::If(branch) => returns_a_value(&branch.body) || returns_a_value(&branch.orelse),
        ast::Stmt::While(repeat) => {
            returns_a_value(&repeat.body) || returns_a_value(&repeat.orelse)
        }
        ast::Stmt::For(iterate) => {
            returns_a_value(&iterate.body) || returns_a_value(&iterate.orelse)
        }
        _ => false,
    })
}
