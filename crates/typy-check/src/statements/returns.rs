//! `return`: the end of a function, with a value its declared result takes (`TY2001`),
//! or `None` for `return` alone.

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast;

use crate::program::Checker;
use crate::typed;

impl Checker<'_> {
    /// Ends the path being checked, after which every local counts as assigned, as no
    /// statement after the end runs to read one.
    fn end_path(&mut self) {
        self.ended = true;
        for local in self.scope.iter_mut().flat_map(|scope| &mut scope.locals) {
            local.assigned = true;
        }
    }

    /// Checks `return value` or `return`, which the resolver lets stand only in a
    /// function; it ends the path, once its value is checked.
    pub(super) fn ret(&mut self, ret: &ast::StmtReturn) -> Option<typed::Stmt> {
        let Some(scope) = &self.scope else {
            let span = ret.span.start()..ret.span.end();
            return self.refuse(Diagnostic::error(
                Code::SYNTAX_ERROR,
                "'return' outside function",
                span,
            ));
        };
        let (returns, function) = (scope.returns, scope.function);
        let value = ret.value.as_ref().map(|value| self.expression(value));
        self.end_path();
        let value = match value {
            Some(value) => Some(value?),
            None => None,
        };
        let ty = value
            .as_ref()
            .map_or_else(|| self.instance("NoneType"), |value| value.ty);
        let span = value
            .as_ref()
            .map_or(ret.span.start()..ret.span.end(), typed::Expr::span);
        if let Some(refusal) = self.widening(ty, returns, span) {
            return self.refuse(refusal);
        }
        if !self.types.is_assignable(ty, returns) {
            let span = value
                .as_ref()
                .map_or(ret.span.start()..ret.span.end(), typed::Expr::span);
            let message = format!(
                "the result of {}() has type '{}', where '{}' is expected",
                self.functions[function].name,
                self.types.display(ty),
                self.types.display(returns)
            );
            return self.refuse(Diagnostic::error(Code::NOT_ASSIGNABLE, message, span));
        }
        Some(typed::Stmt::Return(value))
    }
}
