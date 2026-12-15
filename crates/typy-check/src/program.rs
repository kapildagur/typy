//! The check of a module, in three passes, so a function may call one the module defines
//! later: the signature of each `def`, the module's statements in order, then the body
//! of each function; then the proof that every call the module makes finds what it reaches
//! bound (ADR-0049). Every error is found, and the typed tree given when there is none.

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::ops::Range;

use typy_diagnostics::Diagnostic;
use typy_parser::ast::ModModule;
use typy_resolve::{SymbolTable, Table};
use typy_types::{ClassId, Signature, TypeId, TypeTable};

use crate::builtins::Builtins;
use crate::typed::{TypedModule, Variable};

/// The index the statements of the module count from, after the binding of `__name__`
/// CPython makes before the first, so a call in the first statement is proved to find it
/// bound (ADR-0049).
pub(crate) const FIRST_STATEMENT: usize = 1;

/// The state of a check: the built-ins, the resolver's table of the module's names, the
/// table of the module's types, which starts as the built-ins' table, the module's
/// variables and functions, the function whose body is being checked, the module
/// statement being checked, whether the path being checked has ended, the path at each
/// `break` of each loop around it, the calls the module makes, and the diagnostics found
/// so far.
pub(crate) struct Checker<'check> {
    pub(crate) builtins: &'check Builtins,
    pub(crate) names: &'check Table,
    pub(crate) types: TypeTable,
    pub(crate) variables: Vec<Bound>,
    pub(crate) functions: Vec<Declared>,
    pub(crate) scope: Option<Scope<'check>>,
    pub(crate) statement: usize,
    pub(crate) ended: bool,
    pub(crate) loops: Vec<Vec<Flow>>,
    pub(crate) calls: Vec<CallSite>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

/// A variable as the check knows it: its name and type, the bytes of the binding that
/// fixed the type, whether a statement checked so far assigned it, and, for a module
/// variable, the index of the module statement that first assigned it, from
/// `FIRST_STATEMENT`, or 0 for the `__name__` CPython binds before the first.
pub(crate) struct Bound {
    pub(crate) name: String,
    pub(crate) ty: TypeId,
    pub(crate) fixed: Range<u32>,
    pub(crate) assigned: bool,
    pub(crate) assigned_at: Option<usize>,
}

/// A function of the module as the check knows it: its name, its signature, or none when
/// its `def` is refused, the index of its `def` among the module's statements, from
/// `FIRST_STATEMENT`, the bytes
/// of its name, and the module variables its body reads and the functions it calls.
pub(crate) struct Declared {
    pub(crate) name: String,
    pub(crate) signature: Option<Signature>,
    pub(crate) at: usize,
    pub(crate) span: Range<u32>,
    pub(crate) reads: BTreeSet<usize>,
    pub(crate) calls: BTreeSet<usize>,
}

/// The function whose body is being checked: its index, the resolver's table of its
/// names, its locals, its parameters first, and the type it returns.
pub(crate) struct Scope<'check> {
    pub(crate) function: usize,
    pub(crate) table: &'check Table,
    pub(crate) locals: Vec<Bound>,
    pub(crate) returns: TypeId,
}

/// What the statements checked so far have done on their path: whether it ended, in a
/// `return`, a `break` or a `continue`, and, in a function, whether each of its locals is
/// assigned, or, at module level, whether each module variable is, with the module
/// statement that first assigned it. A function assigns no module variable.
#[derive(Clone)]
pub(crate) struct Flow {
    pub(crate) ended: bool,
    pub(crate) locals: Vec<bool>,
    pub(crate) globals: Vec<(bool, Option<usize>)>,
}

impl Flow {
    /// Returns whether the path assigns the local of `index`; a path that ended assigns
    /// every local, as nothing after its end reads one.
    pub(crate) fn local(&self, index: usize) -> bool {
        self.ended || self.locals.get(index).copied().unwrap_or(false)
    }

    /// Returns whether the path assigns the module variable of `index`, and where; a path
    /// that ended assigns every one, as nothing after its end reads one.
    pub(crate) fn global(&self, index: usize) -> (bool, Option<usize>) {
        let (assigned, at) = self.globals.get(index).copied().unwrap_or((false, None));
        (self.ended || assigned, at)
    }
}

/// A call of a module function a module statement makes, by the statement's index, the
/// function's and the bytes of the call.
pub(crate) struct CallSite {
    pub(crate) statement: usize,
    pub(crate) function: usize,
    pub(crate) span: Range<u32>,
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
        functions: Vec::new(),
        scope: None,
        statement: 0,
        ended: false,
        loops: Vec::new(),
        calls: Vec::new(),
        diagnostics: Vec::new(),
    };
    let mut body: Vec<_> = checker.module_name(table).into_iter().collect();
    checker.declare_functions(module);
    for (index, statement) in module.body.iter().enumerate() {
        checker.statement = FIRST_STATEMENT + index;
        body.extend(checker.statement(statement));
    }
    let functions = checker.check_bodies(module);
    checker.prove_order();
    if checker.diagnostics.is_empty() {
        return Ok(TypedModule {
            types: checker.types,
            variables: checker.variables.into_iter().map(variable).collect(),
            functions,
            body,
        });
    }
    let mut diagnostics = checker.diagnostics;
    diagnostics.sort_by_key(|diagnostic| (diagnostic.span().start, diagnostic.code()));
    Err(diagnostics)
}

/// Returns the typed form of the variable `bound`.
pub(crate) fn variable(bound: Bound) -> Variable {
    Variable {
        name: bound.name,
        ty: bound.ty,
    }
}
