//! Calls: arguments matched to parameters as Python matches them (EXP-16), with CPython's
//! messages, each argument checked against its parameter, and the first overload that
//! takes them.

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast;
use typy_types::{ParameterKind, Signature};

use super::undefined;
use crate::planned;
use crate::program::Checker;
use crate::typed::{Callee, Expr, ExprKind, Fill};

impl Checker<'_> {
    /// Returns the typed form of a call of a function of the module or a built-in one: its
    /// arguments, positional then keyword, checked in order, then matched to the
    /// function's parameters, or to the first overload of the built-in that takes them.
    pub(super) fn call(&mut self, call: &ast::ExprCall) -> Option<Expr> {
        let span = call.span;
        // A variable's name is the variable, never the built-in it hides, and a call of it
        // calls its value.
        let name = match call.func.as_ref() {
            ast::Expr::Name(name) if self.callable(&name.id) => name,
            callee => {
                let callee = self.expression(callee)?;
                let message = format!("'{}' object is not callable", self.class_name(callee.ty));
                return self.refuse(Diagnostic::error(
                    Code::UNSUPPORTED_OPERATION,
                    message,
                    span.start()..span.end(),
                ));
            }
        };
        if let Some(function) = self.defined(&name.id) {
            return self.function_call(call, function);
        }
        let builtins = self.builtins;
        let Some(overloads) = builtins.function(&name.id) else {
            if builtins.class(&name.id).is_some() {
                return self.refuse(planned::planned("calls of classes are", "0.5", name.span));
            }
            let refusal = planned::name(&name.id, name.span)
                .unwrap_or_else(|| undefined(&name.id, name.span));
            return self.refuse(refusal);
        };
        let (arguments, keywords) = self.arguments(call)?;
        let mut refusals = Vec::new();
        for (overload, signature) in overloads.iter().enumerate() {
            let refusal = match bind(signature, call.args.len(), &keywords, &name.id) {
                Ok(fills) => match self.argument_types(signature, &fills, &arguments, &name.id) {
                    None => {
                        return Some(Expr {
                            kind: ExprKind::Call {
                                callee: Callee::Builtin {
                                    name: name.id.clone(),
                                    overload,
                                },
                                arguments,
                                fills,
                            },
                            ty: signature.returns(),
                            span: span.start()..span.end(),
                        });
                    }
                    Some(refusal) => refusal,
                },
                Err(message) => {
                    Diagnostic::error(Code::ARGUMENTS_MISMATCH, message, span.start()..span.end())
                }
            };
            refusals.push(refusal);
        }
        // Arguments that only an overload a later release plans takes are refused as
        // planned (ADR-0051), not as an error CPython does not raise.
        let planned = builtins.planned_function(&name.id).iter().find(|planned| {
            bind(&planned.signature, call.args.len(), &keywords, &name.id).is_ok_and(|fills| {
                self.argument_types(&planned.signature, &fills, &arguments, &name.id)
                    .is_none()
            })
        });
        if let Some(planned) = planned {
            let feature = format!("calls of {}() with these arguments are", name.id);
            return self.refuse(planned::planned(&feature, &planned.release, span));
        }
        if let [refusal] = refusals.as_slice() {
            return self.refuse(refusal.clone());
        }
        self.refuse(Diagnostic::error(
            Code::NOT_ASSIGNABLE,
            format!("no overload of {}() takes these arguments", name.id),
            span.start()..span.end(),
        ))
    }

    /// Returns whether a call of `name` calls a function by that name: a name that is
    /// neither a local nor a module variable.
    fn callable(&self, name: &str) -> bool {
        !self.is_local(name) && (self.defined(name).is_some() || !self.binds(name))
    }

    /// Returns the typed form of a call of the module function `function`, whose `def`
    /// fixed its signature; a call of one whose `def` is refused is not reported again.
    fn function_call(&mut self, call: &ast::ExprCall, function: usize) -> Option<Expr> {
        let span = call.span;
        let (arguments, keywords) = self.arguments(call)?;
        let declared = &self.functions[function];
        let name = declared.name.clone();
        let signature = declared.signature.clone()?;
        let fills = match bind(&signature, call.args.len(), &keywords, &name) {
            Ok(fills) => fills,
            Err(message) => {
                let span = span.start()..span.end();
                return self.refuse(Diagnostic::error(Code::ARGUMENTS_MISMATCH, message, span));
            }
        };
        if let Some(refusal) = self.argument_types(&signature, &fills, &arguments, &name) {
            return self.refuse(refusal);
        }
        self.called(function, span.start()..span.end());
        Some(Expr {
            kind: ExprKind::Call {
                callee: Callee::Function(function),
                arguments,
                fills,
            },
            ty: signature.returns(),
            span: span.start()..span.end(),
        })
    }

    /// Returns the arguments of `call` checked in the order Python evaluates them,
    /// positional then keyword, with the names of the keywords, or nothing when one is
    /// refused.
    fn arguments(&mut self, call: &ast::ExprCall) -> Option<(Vec<Expr>, Vec<String>)> {
        let mut arguments = Vec::new();
        let mut keywords = Vec::new();
        let mut refused = false;
        for argument in &call.args {
            match self.expression(argument) {
                Some(argument) => arguments.push(argument),
                None => refused = true,
            }
        }
        for keyword in &call.keywords {
            let Some(name) = &keyword.arg else {
                let refusal = planned::planned("unpacking with ** is", "0.9", keyword.span);
                self.diagnostics.push(refusal);
                refused = true;
                continue;
            };
            match self.expression(&keyword.value) {
                Some(argument) => {
                    arguments.push(argument);
                    keywords.push(name.clone());
                }
                None => refused = true,
            }
        }
        (!refused).then_some((arguments, keywords))
    }

    /// Returns the refusal of the first argument whose type its parameter does not take,
    /// if one does not.
    fn argument_types(
        &mut self,
        signature: &Signature,
        fills: &[Fill],
        arguments: &[Expr],
        function: &str,
    ) -> Option<Diagnostic> {
        for (parameter, fill) in signature.parameters().iter().zip(fills) {
            for &index in fill.indexes() {
                let argument = &arguments[index];
                if let Some(refusal) = self.widening(argument.ty, parameter.ty(), argument.span()) {
                    return Some(refusal);
                }
                if !self.types.is_assignable(argument.ty, parameter.ty()) {
                    let message = format!(
                        "argument '{}' of {function}() has type '{}', where '{}' is expected",
                        parameter.name(),
                        self.types.display(argument.ty),
                        self.types.display(parameter.ty())
                    );
                    return Some(Diagnostic::error(
                        Code::NOT_ASSIGNABLE,
                        message,
                        argument.span(),
                    ));
                }
            }
        }
        None
    }
}

/// Returns what fills each parameter of `signature` for `positional` positional arguments
/// and the keyword arguments `keywords`, or CPython's message of why they do not match,
/// checked in CPython's order: keywords, then too many positional arguments, then those
/// missing.
fn bind(
    signature: &Signature,
    positional: usize,
    keywords: &[String],
    function: &str,
) -> Result<Vec<Fill>, String> {
    let parameters = signature.parameters();
    let mut fills: Vec<Option<Fill>> = vec![None; parameters.len()];
    let slots: Vec<usize> = (0..parameters.len())
        .filter(|&index| {
            matches!(
                parameters[index].kind(),
                ParameterKind::PositionalOnly | ParameterKind::PositionalOrKeyword
            )
        })
        .collect();
    for (argument, &slot) in slots.iter().enumerate().take(positional) {
        fills[slot] = Some(Fill::Argument(argument));
    }
    let rest = parameters
        .iter()
        .position(|parameter| parameter.kind() == ParameterKind::VarPositional);
    if let Some(rest) = rest {
        fills[rest] = Some(Fill::Arguments(
            (slots.len().min(positional)..positional).collect(),
        ));
    }
    for (offset, keyword) in keywords.iter().enumerate() {
        let slot = parameters.iter().position(|parameter| {
            parameter.name() == keyword
                && matches!(
                    parameter.kind(),
                    ParameterKind::PositionalOrKeyword | ParameterKind::KeywordOnly
                )
        });
        match slot {
            Some(slot) if fills[slot].is_some() => {
                return Err(format!(
                    "{function}() got multiple values for argument '{keyword}'"
                ));
            }
            Some(slot) => fills[slot] = Some(Fill::Argument(positional + offset)),
            None if parameters
                .iter()
                .any(|parameter| parameter.name() == keyword) =>
            {
                return Err(format!(
                    "{function}() got some positional-only arguments passed as keyword \
                     arguments: '{keyword}'"
                ));
            }
            None => {
                return Err(format!(
                    "{function}() got an unexpected keyword argument '{keyword}'"
                ));
            }
        }
    }
    if positional > slots.len() && rest.is_none() {
        return Err(too_many(signature, slots.len(), positional, function));
    }
    for kind in ["positional", "keyword-only"] {
        let missing: Vec<&str> = parameters
            .iter()
            .zip(&fills)
            .filter(|(parameter, fill)| {
                let keyword_only = parameter.kind() == ParameterKind::KeywordOnly;
                fill.is_none()
                    && !parameter.has_default()
                    && keyword_only == (kind == "keyword-only")
            })
            .map(|(parameter, _)| parameter.name())
            .collect();
        if !missing.is_empty() {
            let plural = if missing.len() == 1 { "" } else { "s" };
            return Err(format!(
                "{function}() missing {} required {kind} argument{plural}: {}",
                missing.len(),
                names(&missing)
            ));
        }
    }
    Ok(fills
        .into_iter()
        .map(|fill| fill.unwrap_or(Fill::Default))
        .collect())
}

/// Returns CPython's message for more positional arguments than `slots` parameters take.
fn too_many(signature: &Signature, slots: usize, given: usize, function: &str) -> String {
    let required = signature
        .parameters()
        .iter()
        .take(slots)
        .filter(|parameter| !parameter.has_default())
        .count();
    let takes = if required == slots {
        let plural = if slots == 1 { "" } else { "s" };
        format!("{slots} positional argument{plural}")
    } else {
        format!("from {required} to {slots} positional arguments")
    };
    let were = if given == 1 { "was" } else { "were" };
    format!("{function}() takes {takes} but {given} {were} given")
}

/// Returns one name or more as CPython lists them: `'a'`, `'a' and 'b'`, `'a', 'b', and
/// 'c'`.
fn names(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("'{name}'")).collect();
    let last = quoted.len() - 1;
    match last {
        0 => quoted[0].clone(),
        1 => format!("{} and {}", quoted[0], quoted[1]),
        _ => format!("{}, and {}", quoted[..last].join(", "), quoted[last]),
    }
}
