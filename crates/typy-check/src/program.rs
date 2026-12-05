//! The check of a module: each statement in order, every error found, and the typed tree
//! when there is none.

#[cfg(test)]
mod tests;

use std::ops::Range;

use typy_diagnostics::Diagnostic;
use typy_parser::ast::ModModule;
use typy_resolve::{SymbolTable, Table};
use typy_types::{ClassId, TypeId, TypeTable};

use crate::builtins::Builtins;
use crate::typed::{TypedModule, Variable};

/// The state of a check: the built-ins, the resolver's table of the module's names, the
/// table of the module's types, which starts as the built-ins' table, the module
/// variables bound so far, and the diagnostics found so far.
pub(crate) struct Checker<'check> {
    pub(crate) builtins: &'check Builtins,
    pub(crate) names: &'check Table,
    pub(crate) types: TypeTable,
    pub(crate) variables: Vec<Bound>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

/// A variable as the check knows it: its name and type, the bytes of the binding that
/// fixed the type, and whether a statement checked so far assigned it.
pub(crate) struct Bound {
    pub(crate) name: String,
    pub(crate) ty: TypeId,
    pub(crate) fixed: Range<u32>,
    pub(crate) assigned: bool,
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

/// Returns the typed tree of `module`, whose names the resolver's `table` gives, or every
/// diagnostic the checker finds in it, sorted by where each starts, then by code.
pub fn check_module(
    module: &ModModule,
    table: &SymbolTable,
    builtins: &Builtins,
) -> Result<TypedModule, Vec<Diagnostic>> {
    let mut checker = Checker {
        builtins,
        names: table.module(),
        types: builtins.types().clone(),
        variables: Vec::new(),
        diagnostics: Vec::new(),
    };
    let body: Vec<_> = module
        .body
        .iter()
        .filter_map(|statement| checker.statement(statement))
        .collect();
    if checker.diagnostics.is_empty() {
        let variables = checker
            .variables
            .into_iter()
            .map(|bound| Variable {
                name: bound.name,
                ty: bound.ty,
            })
            .collect();
        return Ok(TypedModule {
            types: checker.types,
            variables,
            body,
        });
    }
    let mut diagnostics = checker.diagnostics;
    diagnostics.sort_by_key(|diagnostic| (diagnostic.span().start, diagnostic.code()));
    Err(diagnostics)
}
