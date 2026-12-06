//! The body of each function, checked after the module's statements, so every module
//! variable it reads has the type its first binding fixed: its parameters are its first
//! locals, and a body that can reach its end returns `None`, which the declared result
//! must take (`TY2008`).

use typy_diagnostics::{Code, Diagnostic};
use typy_parser::ast::{self, ModModule};
use typy_resolve::{Table, TableKind};

use crate::program::{Checker, Scope, variable};
use crate::typed;

impl Checker<'_> {
    /// Returns the typed form of each function of the module, in the order of its `def`,
    /// or none for a function whose `def` is refused.
    pub(crate) fn check_bodies(&mut self, module: &ModModule) -> Vec<typed::Function> {
        let definitions = module.body.iter().filter_map(|statement| match statement {
            ast::Stmt::FunctionDef(def) => Some(def),
            _ => None,
        });
        let mut functions = Vec::new();
        for (index, def) in definitions.enumerate() {
            functions.extend(self.body(index, def));
        }
        functions
    }

    /// Returns the typed form of the function `index`, whose `def` is `def`.
    fn body(&mut self, index: usize, def: &ast::StmtFunctionDef) -> Option<typed::Function> {
        let signature = self.functions[index].signature.clone()?;
        let names = self.names;
        let table = table_of(names, def);
        self.scope = Some(Scope {
            function: index,
            table,
            locals: Vec::new(),
            returns: signature.returns(),
        });
        for (parameter, argument) in signature.parameters().iter().zip(parameters(def)) {
            let span = argument.span.start()..argument.span.end();
            self.declare(parameter.name(), parameter.ty(), span, true);
        }
        let body: Vec<typed::Stmt> = def
            .body
            .iter()
            .filter_map(|statement| self.statement(statement))
            .collect();
        let none = self.instance("NoneType");
        let ends = !def
            .body
            .iter()
            .any(|statement| matches!(statement, ast::Stmt::Return(_)));
        if ends && !self.types.is_assignable(none, signature.returns()) {
            let message = format!(
                "{}() can reach its end, which returns None, and is declared to return {}",
                def.name,
                self.types.display(signature.returns())
            );
            let span = def.span.start()..def.span.end();
            self.diagnostics
                .push(Diagnostic::error(Code::MISSING_RETURN, message, span));
        }
        let scope = self.scope.take().expect("the function being checked");
        Some(typed::Function {
            name: def.name.clone(),
            parameters: signature.parameters().len(),
            locals: scope.locals.into_iter().map(variable).collect(),
            returns: signature.returns(),
            body,
        })
    }
}

/// Returns the resolver's table of the module function `def`, the module's child of its
/// kind, name and start.
fn table_of<'table>(module: &'table Table, def: &ast::StmtFunctionDef) -> &'table Table {
    module
        .children()
        .iter()
        .find(|table| {
            (table.kind(), table.name(), table.start())
                == (
                    TableKind::Function,
                    def.name.as_str(),
                    Some(def.span.start()),
                )
        })
        .expect("the resolver makes a table for each function")
}

/// Returns the parameters of `def`, in the order of its signature.
fn parameters(def: &ast::StmtFunctionDef) -> impl Iterator<Item = &ast::Arg> {
    let arguments = &def.args;
    arguments
        .posonlyargs
        .iter()
        .chain(&arguments.args)
        .chain(&arguments.kwonlyargs)
}
