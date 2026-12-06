//! The proof that every call the module makes finds what it reaches bound (ADR-0049):
//! each module variable the called function reads, through every function it calls, is
//! assigned, and each of those functions defined, by a statement before the call. A call
//! the checker cannot prove so is refused with CPython's message for the `NameError` it
//! would raise (`TY2007`), so a program never reads a variable that is not set.

use std::collections::BTreeSet;
use std::ops::Range;

use typy_diagnostics::{Code, Diagnostic};

use crate::program::{CallSite, Checker};

impl Checker<'_> {
    /// Records a call of the module function `function` at `span`: an edge of the call
    /// graph in a function, or a call to prove at module level.
    pub(crate) fn called(&mut self, function: usize, span: Range<u32>) {
        match &self.scope {
            Some(scope) => {
                let caller = scope.function;
                self.functions[caller].calls.insert(function);
            }
            None => self.calls.push(CallSite {
                statement: self.statement,
                function,
                span,
            }),
        }
    }

    /// Refuses each call of the module whose reach a statement before it does not bind.
    pub(crate) fn prove_order(&mut self) {
        let refusals: Vec<Diagnostic> = self
            .calls
            .iter()
            .filter_map(|site| {
                let name = self.unbound(site)?;
                Some(
                    Diagnostic::error(
                        Code::POSSIBLY_UNASSIGNED,
                        format!("name '{name}' is not defined"),
                        site.span.clone(),
                    )
                    .with_span_label(format!("'{name}' is bound only after this call")),
                )
            })
            .collect();
        self.diagnostics.extend(refusals);
    }

    /// Returns the name of a function or a module variable the call `site` reaches that
    /// no statement before it binds, if there is one.
    fn unbound(&self, site: &CallSite) -> Option<String> {
        let mut seen = BTreeSet::new();
        let mut reached = vec![site.function];
        while let Some(function) = reached.pop() {
            if !seen.insert(function) {
                continue;
            }
            let declared = &self.functions[function];
            if declared.at >= site.statement {
                return Some(declared.name.clone());
            }
            let unset = declared.reads.iter().find(|&&variable| {
                self.variables[variable]
                    .assigned_at
                    .is_none_or(|at| at >= site.statement)
            });
            if let Some(&variable) = unset {
                return Some(self.variables[variable].name.clone());
            }
            reached.extend(&declared.calls);
        }
        None
    }
}
