//! The check of a module: each statement in order, every error found, and the typed tree
//! when there is none.

#[cfg(test)]
mod tests;

use typy_diagnostics::Diagnostic;
use typy_parser::ast::{ModModule, Stmt};
use typy_types::{ClassId, TypeId, TypeTable};

use crate::builtins::Builtins;
use crate::planned;
use crate::typed::{self, TypedModule};

/// The state of a check: the built-ins, the table of the module's types, which starts as
/// the built-ins' table, and the diagnostics found so far.
pub(crate) struct Checker<'builtins> {
    pub(crate) builtins: &'builtins Builtins,
    pub(crate) types: TypeTable,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

impl Checker<'_> {
    /// Returns the built-in class `name`, which the stubs declare.
    pub(crate) fn class(&self, name: &str) -> ClassId {
        self.builtins
            .class(name)
            .expect("the stubs declare each class the checker names")
    }

    /// Returns the type of an instance of the built-in class `name`.
    pub(crate) fn instance(&mut self, name: &str) -> TypeId {
        let class = self.class(name);
        self.types.instance(class)
    }

    /// Records `diagnostic`, and returns nothing, as the expression it refuses has no
    /// type: what contains it is not reported again (DIA-07).
    pub(crate) fn refuse<T>(&mut self, diagnostic: Diagnostic) -> Option<T> {
        self.diagnostics.push(diagnostic);
        None
    }
}

/// Returns the typed tree of `module`, or every diagnostic the checker finds in it,
/// sorted by where each starts, then by code.
pub fn check_module(
    module: &ModModule,
    builtins: &Builtins,
) -> Result<TypedModule, Vec<Diagnostic>> {
    let mut checker = Checker {
        builtins,
        types: builtins.types().clone(),
        diagnostics: Vec::new(),
    };
    let mut body = Vec::new();
    for statement in &module.body {
        match statement {
            Stmt::Expr(statement) => {
                if let Some(expression) = checker.expression(&statement.value) {
                    body.push(typed::Stmt::Expr(expression));
                }
            }
            other => checker.diagnostics.push(planned::statement(other)),
        }
    }
    if checker.diagnostics.is_empty() {
        return Ok(TypedModule {
            types: checker.types,
            body,
        });
    }
    let mut diagnostics = checker.diagnostics;
    diagnostics.sort_by_key(|diagnostic| (diagnostic.span().start, diagnostic.code()));
    Err(diagnostics)
}
