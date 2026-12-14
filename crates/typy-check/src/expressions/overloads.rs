//! Calls of the built-ins: a built-in function, or a built-in class, which makes a value
//! through its `__new__`, takes the first overload that takes the arguments; arguments
//! only an overload a later release plans takes are refused as planned (ADR-0051).

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast;
use typy_types::{ClassId, Signature, TypeId};

use super::calls::bind;
use crate::builtins::Planned;
use crate::planned;
use crate::program::Checker;
use crate::typed::{Callee, Expr, ExprKind, Fill, MethodRef};

/// The overload a call takes: its index, what fills each of its parameters, and the
/// type it returns.
type Taken = (usize, Vec<Fill>, TypeId);

impl Checker<'_> {
    /// Returns the typed form of a call of the built-in function `name`, of the
    /// signatures `overloads`.
    pub(super) fn builtin_call(
        &mut self,
        call: &ast::ExprCall,
        name: &str,
        overloads: &[Signature],
    ) -> Option<Expr> {
        let (arguments, keywords) = self.arguments(call)?;
        let builtins = self.builtins;
        let planned = builtins.planned_function(name);
        let taken = self.overload(name, (overloads, planned), call, (&arguments, &keywords));
        let (overload, fills, ty) = match taken {
            Ok(taken) => taken,
            Err(refusal) => return self.refuse(refusal),
        };
        let callee = Callee::Builtin {
            name: name.to_owned(),
            overload,
        };
        Some(called(callee, arguments, fills, ty, call.span))
    }

    /// Returns the typed form of a call of the built-in class `class`, named `name`,
    /// which makes a value through the overload of the `__new__` it finds that takes the
    /// arguments, its first parameter, `cls`, taking the class. A class with no `__new__`
    /// is refused as planned, as its calls are.
    pub(super) fn construct(
        &mut self,
        call: &ast::ExprCall,
        class: ClassId,
        name: &ast::ExprName,
    ) -> Option<Expr> {
        let Some(found) = self.find_method(class, "__new__") else {
            // `object()` comes with LIB-57.
            return self.refuse(planned::planned("calls of classes are", "0.11", name.span));
        };
        let owner = found.owner;
        let overloads: Vec<Signature> = found.overloads.iter().map(without_cls).collect();
        let planned: Vec<Planned> = found
            .planned
            .iter()
            .map(|planned| Planned {
                signature: without_cls(&planned.signature),
                release: planned.release.clone(),
            })
            .collect();
        let (arguments, keywords) = self.arguments(call)?;
        let taken = self.overload(
            &name.id,
            (&overloads, &planned),
            call,
            (&arguments, &keywords),
        );
        let (overload, fills, ty) = match taken {
            Ok(taken) => taken,
            Err(refusal) => return self.refuse(refusal),
        };
        // `bool.__new__` reads the truth of its argument, as `if` does, through the
        // `__bool__` or the `__len__` of its class, so the call is given that truth.
        let arguments = if self.types.class(owner).name() == "bool" {
            arguments
                .into_iter()
                .map(|argument| self.value_truth(argument))
                .collect::<Option<Vec<Expr>>>()?
        } else {
            arguments
        };
        let method = MethodRef {
            class: owner,
            name: "__new__".to_owned(),
            overload,
        };
        Some(called(Callee::New(method), arguments, fills, ty, call.span))
    }

    /// Returns the first of `overloads` that takes the call's `arguments`, given by
    /// position and then by the names `keywords`; or the refusal: as planned when one of
    /// `planned` takes them or an overload refuses them as planned, else the refusal of
    /// the one overload, or that none takes them.
    fn overload(
        &mut self,
        name: &str,
        (overloads, planned): (&[Signature], &[Planned]),
        call: &ast::ExprCall,
        (arguments, keywords): (&[Expr], &[String]),
    ) -> Result<Taken, Diagnostic> {
        let span = call.span;
        let positional = call.args.len();
        let mut refusals = Vec::new();
        for (overload, signature) in overloads.iter().enumerate() {
            match bind(signature, positional, keywords, name) {
                Ok(fills) => match self.argument_types(signature, &fills, arguments, name) {
                    None => return Ok((overload, fills, signature.returns())),
                    Some(refusal) => refusals.push(refusal),
                },
                Err(message) => refusals.push(Diagnostic::error(
                    Code::ARGUMENTS_MISMATCH,
                    message,
                    span.start()..span.end(),
                )),
            }
        }
        for planned in planned {
            if let Ok(fills) = bind(&planned.signature, positional, keywords, name)
                && self
                    .argument_types(&planned.signature, &fills, arguments, name)
                    .is_none()
            {
                let feature = format!("calls of {name}() with these arguments are");
                return Err(planned::planned(&feature, &planned.release, span));
            }
        }
        // An overload that takes the arguments once a later release does, such as with a
        // `bool` where it expects an `int`, makes the call planned, not an error.
        let planned = refusals
            .iter()
            .position(|refusal| refusal.code() == Code::PLANNED);
        match (planned, refusals.len()) {
            (Some(index), _) => Err(refusals.swap_remove(index)),
            (None, 1) => Err(refusals.remove(0)),
            (None, _) => Err(Diagnostic::error(
                Code::NOT_ASSIGNABLE,
                format!("no overload of {name}() takes these arguments"),
                span.start()..span.end(),
            )),
        }
    }
}

/// Returns the signature of a `__new__` without its first parameter, `cls`, which the
/// class called fills.
fn without_cls(signature: &Signature) -> Signature {
    Signature::new(signature.parameters()[1..].to_vec(), signature.returns())
}

/// Returns the typed call of `callee` with `arguments`, filled by `fills`, of type `ty`.
fn called(
    callee: Callee,
    arguments: Vec<Expr>,
    fills: Vec<Fill>,
    ty: TypeId,
    span: typy_lexer::Span,
) -> Expr {
    Expr {
        kind: ExprKind::Call {
            callee,
            arguments,
            fills,
        },
        ty,
        span: span.start()..span.end(),
    }
}
