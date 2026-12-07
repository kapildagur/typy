//! The functions of the module: each a TyIR function whose parameters the caller lends,
//! whose locals each own their value, and whose `return` gives the caller a value it owns,
//! releasing what the function owns first.

use typy_check::{Function, TypedModule};
use typy_ir::Terminator;

use crate::lowerer::{Lowerer, representation};
use crate::ownership::Lowered;

/// Returns the TyIR of `function`, of `module`: a parameter for each of its parameters
/// that holds a value, then its statements, each path up to its first `return`, or to
/// the function's end, which returns `None`.
pub(crate) fn lower(module: &TypedModule, function: &Function) -> typy_ir::Function {
    let types = module.types();
    let returns = representation(types, function.returns());
    let locals = function
        .locals()
        .iter()
        .map(|local| representation(types, local.ty()))
        .collect();
    let mut lowerer = Lowerer::new(module, function.name(), returns, locals);
    for (index, parameter) in function.parameters().iter().enumerate() {
        let ty = lowerer.representation(parameter.ty());
        if ty != typy_ir::Ty::None {
            lowerer.locals[index] = Lowered::borrowed(lowerer.builder.parameter(ty));
        }
    }
    for statement in function.body() {
        lowerer.statement(statement);
    }
    if lowerer.builder.current().is_some() {
        lowerer.release_locals();
        lowerer.builder.terminate(Terminator::Return(None));
    }
    lowerer.builder.build()
}

impl Lowerer<'_> {
    /// Lowers `return value`: the value, retained when the frame borrows it, as the caller
    /// owns the result; then each local the function owns released.
    pub(crate) fn ret(&mut self, value: Option<Lowered>) {
        let result = value.and_then(|value| {
            let held = value.value?;
            if !value.owned {
                self.builder.retain(held);
            }
            Some(held)
        });
        self.release_locals();
        self.builder.terminate(Terminator::Return(result));
    }

    /// Releases each local the function owns, where its path ends.
    pub(crate) fn release_locals(&mut self) {
        for local in self.locals.clone() {
            local.release(&mut self.builder);
        }
    }
}
