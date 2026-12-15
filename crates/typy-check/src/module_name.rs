//! The name of the module, `__name__`, which CPython binds to `"__main__"` in the main
//! module before its first statement runs (STD-08). It is a module variable of type
//! `str`, as CPython's own is, made only where the module reads or binds the name, so a
//! program that never names it holds no such variable.

#[cfg(test)]
mod tests;

use typy_lexer::Text;
use typy_resolve::{Scope, SymbolTable};

use crate::program::Checker;
use crate::typed::{Constant, Expr, ExprKind, Stmt};

/// The variable CPython binds to the module's name.
const NAME: &str = "__name__";

/// The name of the main module, the one `python file.py` runs.
const MAIN: &str = "__main__";

impl Checker<'_> {
    /// Returns the assignment of `"__main__"` to `__name__`, a module variable bound
    /// before any statement, when a scope of `table` names the module's `__name__`.
    pub(crate) fn module_name(&mut self, table: &SymbolTable) -> Option<Stmt> {
        let module = table.module();
        let named = table.tables().any(|scope| {
            scope.symbol(NAME).is_some_and(|symbol| {
                std::ptr::eq(scope, module)
                    || matches!(
                        symbol.scope(),
                        Scope::GlobalImplicit | Scope::GlobalExplicit
                    )
            })
        });
        if !named {
            return None;
        }
        let ty = self.instance("str");
        // CPython's binding has no place in the source, so it is held at no bytes.
        self.statement = 0;
        let place = self.declare(NAME, ty, 0..0, true);
        Some(Stmt::Assign {
            targets: vec![place],
            value: Expr {
                kind: ExprKind::Constant(Constant::Str(Text::from(MAIN))),
                ty,
                span: 0..0,
            },
        })
    }
}
