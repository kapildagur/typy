//! The conditional expression `body if test else orelse` (EXP-11): the test read for its
//! truth, then one of the two values, whose type is the join of theirs: the wider where
//! one type takes the other, as `int` takes a `bool`, else their union, which a later
//! release gives values of.

use typy_lexer::Span;
use typy_parser::ast;
use typy_types::{Type, TypeId};

use crate::planned;
use crate::program::Checker;
use crate::typed::{Expr, ExprKind};

impl Checker<'_> {
    /// Returns the typed form of `body if test else orelse`, with each part checked in
    /// order, or nothing when one is refused.
    pub(super) fn conditional(&mut self, expression: &ast::ExprIfExp) -> Option<Expr> {
        let test = self.truth(&expression.test);
        let body = self.expression(&expression.body);
        let orelse = self.expression(&expression.orelse);
        let (test, body, orelse) = (test?, body?, orelse?);
        let span = expression.span;
        let ty = self.joined(&[&body, &orelse], span)?;
        Some(Expr {
            kind: ExprKind::IfExp {
                test: Box::new(test),
                body: Box::new(body),
                orelse: Box::new(orelse),
            },
            ty,
            span: span.start()..span.end(),
        })
    }

    /// Returns the join of the types of `values`, one of which a later release gives values
    /// of: the type that takes every other, unless that takes a `bool` where an `int` is
    /// expected, which is planned, as is a join that is a union: for 0.6 when `None` is a
    /// member, as `T | None` is, else for 0.8.
    pub(super) fn joined(&mut self, values: &[&Expr], span: Span) -> Option<TypeId> {
        let ty = values[1..]
            .iter()
            .fold(values[0].ty, |ty, value| self.types.join(ty, value.ty));
        let none = self.instance("NoneType");
        if let Type::Union(members) = self.types.get(ty) {
            let release = if members.contains(&none) {
                "0.6"
            } else {
                "0.8"
            };
            let feature = format!("values of type '{}' are", self.types.display(ty));
            return self.refuse(planned::planned(&feature, release, span));
        }
        for value in values {
            if let Some(refusal) = self.widening(value.ty, ty, value.span()) {
                return self.refuse(refusal);
            }
        }
        Some(ty)
    }
}
