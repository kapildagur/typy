//! The functions of the module: each a TyIR function whose parameters the caller lends,
//! whose locals each own their value, and whose `return` gives the caller a value it owns,
//! releasing what the function owns first.

use typy_check::{Function, TypedModule};
use typy_ir::Terminator;

use crate::lowerer::{Lowerer, representation};
use crate::ownership::Lowered;

/// Returns the TyIR of `function`, of `module`: a parameter for each of its parameters
/// that holds a value, then its statements up to its first `return`, or to its end,
/// which returns `None`.
pub(crate) fn lower(module: &TypedModule, function: &Function) -> typy_ir::Function {
    let returns = representation(module.types(), function.returns());
    let mut lowerer = Lowerer::new(module, function.name(), returns, function.locals().len());
    for (index, parameter) in function.parameters().iter().enumerate() {
        let ty = lowerer.representation(parameter.ty());
        if ty != typy_ir::Ty::None {
            lowerer.locals[index] = Lowered::borrowed(lowerer.builder.parameter(ty));
        }
    }
    for statement in function.body() {
        lowerer.statement(statement);
    }
    let end = lowerer.ended.take().unwrap_or_else(|| {
        lowerer.release_locals();
        Terminator::Return(None)
    });
    lowerer.builder.finish(end)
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
        self.ended = Some(Terminator::Return(result));
    }

    /// Releases each local the function owns.
    pub(crate) fn release_locals(&mut self) {
        for local in std::mem::take(&mut self.locals) {
            local.release(&mut self.builder);
        }
    }
}
