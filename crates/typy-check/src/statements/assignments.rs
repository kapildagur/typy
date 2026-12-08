//! Assignments: `a = b = value`, `a: T = value` and `a += value`, which bind module
//! variables, or locals in a function (SMT-01).

use std::ops::Range;

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast;
use typy_types::{Type, TypeId};

use crate::annotations;
use crate::planned;
use crate::program::Checker;
use crate::typed::{self, Target};
use crate::variables::fixed_here;

impl Checker<'_> {
    /// Checks `targets = value`: the value first, then each target in order.
    pub(super) fn assign(&mut self, assign: &ast::StmtAssign) -> Option<typed::Stmt> {
        let value = self.expression(&assign.value);
        let ty = value
            .as_ref()
            .map_or_else(|| self.types.intern(Type::Error), |value| value.ty);
        let span = assign.value.span();
        let targets: Vec<Option<Target>> = assign
            .targets
            .iter()
            .map(|target| self.target(target, ty, span.start()..span.end()))
            .collect();
        let targets = targets.into_iter().collect::<Option<Vec<Target>>>()?;
        Some(typed::Stmt::Assign {
            targets,
            value: value?,
        })
    }

    /// Checks `target: annotation` and `target: annotation = value`: the annotation fixes
    /// the variable's type, so it comes before the first assignment, and the value must
    /// be of that type.
    pub(super) fn annotated(&mut self, annotated: &ast::StmtAnnAssign) -> Option<typed::Stmt> {
        let ast::Expr::Name(name) = annotated.target.as_ref() else {
            return self.refuse(planned::expression(&annotated.target));
        };
        let span = name.span.start()..name.span.end();
        if let Some(function) = self.defined_before(&name.id) {
            return self.refuse(self.redefined(function, "annotated", span));
        }
        if let Some(place) = self.place(&name.id) {
            let message = format!("'{}' is annotated after its type is fixed", name.id);
            let diagnostic = Diagnostic::error(Code::TYPE_CHANGED, message, span);
            let fixed = self.bound(place).fixed.clone();
            return self.refuse(fixed_here(diagnostic, fixed));
        }
        let builtins = self.builtins;
        let annotation = annotations::read(&annotated.annotation, &mut self.types, &|class| {
            builtins.class(class)
        });
        let place = annotated.annotation.span();
        let ty = match annotation {
            Ok(ty) => self.held(ty, place),
            Err(part) => {
                self.diagnostics.push(planned::annotation(part));
                self.types.intern(Type::Error)
            }
        };
        let declared = self.declare(&name.id, ty, place.start()..place.end(), false);
        let value = annotated.value.as_deref()?;
        let Some(value) = self.expression(value) else {
            // The variable counts as assigned, so its reads are not reported again
            // (DIA-07).
            self.rebind(declared, ty, place.start()..place.end());
            return None;
        };
        let index = self.rebind(declared, value.ty, value.span())?;
        Some(typed::Stmt::Assign {
            targets: vec![index],
            value,
        })
    }

    /// Checks `target OP= value` as `target = target OP value`.
    pub(super) fn augmented(&mut self, augmented: &ast::StmtAugAssign) -> Option<typed::Stmt> {
        let ast::Expr::Name(name) = augmented.target.as_ref() else {
            return self.refuse(planned::expression(&augmented.target));
        };
        let operation = ast::ExprBinOp {
            left: augmented.target.clone(),
            op: augmented.op,
            right: augmented.value.clone(),
            span: augmented.span,
        };
        let value = self.binary(&operation)?;
        let place = self.place(&name.id).expect("a variable its read finds");
        let index = self.rebind(place, value.ty, value.span())?;
        Some(typed::Stmt::Assign {
            targets: vec![index],
            value,
        })
    }

    /// Binds `target`, a name, to a value of type `ty` written at `value`, and returns
    /// where it is held, or refuses a target of a kind a later release plans, or the name
    /// of a function, whose type its `def` fixed.
    pub(super) fn target(
        &mut self,
        target: &ast::Expr,
        ty: TypeId,
        value: Range<u32>,
    ) -> Option<Target> {
        let ast::Expr::Name(name) = target else {
            return self.refuse(planned::expression(target));
        };
        if let Some(function) = self.defined_before(&name.id) {
            return self.refuse(self.redefined(function, "assigned", value));
        }
        if let Some(place) = self.place(&name.id) {
            return self.rebind(place, ty, value);
        }
        let ty = self.held(ty, target.span());
        Some(self.declare(&name.id, ty, name.span.start()..name.span.end(), true))
    }
}
