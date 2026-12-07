//! The conditional expression `body if test else orelse` (EXP-11): the test read for its
//! truth, then one of the two values, whose type is the join of theirs: the wider where
//! one type takes the other, as `int` takes a `bool`, else their union, which a later
//! release gives values of.

use typy_parser::ast;
use typy_types::Type;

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
        let ty = self.types.join(body.ty, orelse.ty);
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
        for branch in [&body, &orelse] {
            if let Some(refusal) = self.widening(branch.ty, ty, branch.span()) {
                return self.refuse(refusal);
            }
        }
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
}
