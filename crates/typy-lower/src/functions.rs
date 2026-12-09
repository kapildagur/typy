//! The functions of the module: each a TyIR function whose parameters the caller lends,
//! whose locals each own their value, and whose `return` gives the caller a value it owns,
//! releasing what the function owns first. A call may raise (ADR-0041): its path that
//! raises releases what the frame owns and propagates the exception to the caller.

use typy_check::{Expr, Fill, Function, TypedModule};
use typy_ir::{RaisingOperation, Successor, Terminator, Ty, Value};

use crate::lowerer::{Lowerer, Source, representation};
use crate::ownership::Lowered;

/// Returns the TyIR of `function`, of `module` and of the source `source`: a parameter
/// for each of its parameters that holds a value, then its statements, each path up to
/// its first `return`, or to the function's end, which returns `None`.
pub(crate) fn lower(
    module: &TypedModule,
    source: Source<'_>,
    function: &Function,
) -> typy_ir::Function {
    let types = module.types();
    let returns = representation(types, function.returns());
    let locals = function
        .locals()
        .iter()
        .map(|local| representation(types, local.ty()))
        .collect();
    let mut lowerer = Lowerer::new(module, source, function.name(), returns, locals);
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

    /// Ends the block being built, where an exception is being raised: each value the
    /// frame holds released, the last held first, then each local, and in the module's
    /// code each global cleared; then the exception goes to the caller.
    pub(crate) fn propagate(&mut self) {
        for value in self.held.clone().into_iter().rev() {
            value.release(&mut self.builder);
        }
        self.release_locals();
        if self.module_code {
            self.clear();
        }
        self.builder.terminate(Terminator::Propagate);
    }

    /// Lowers `call`, a call of the module function `index` written at the byte `at` of
    /// the source: its arguments evaluated in order, each held until the call returns,
    /// then passed in the order of its parameters, each that holds a value, which the
    /// callee borrows. When the call raises, its path propagates the exception; when it
    /// returns, the arguments the frame owns are released, and the result is the frame's.
    pub(crate) fn call(
        &mut self,
        index: usize,
        (arguments, fills): (&[Expr], &[Fill]),
        at: u32,
    ) -> Lowered {
        let held = self.held.len();
        let lowered = self.evaluate_all(arguments);
        let values = fills
            .iter()
            .filter_map(|fill| lowered[fill.indexes()[0]].value)
            .collect();
        let function = &self.functions[index];
        let returns = self.representation(function.returns());
        let given: Vec<Ty> = (returns != Ty::None)
            .then_some(returns)
            .into_iter()
            .collect();
        let name = function.name().to_owned();
        let line = self.source.line(at);
        let results = self.may_raise(&given, |ok, error| Terminator::Call {
            function: name,
            arguments: values,
            line,
            ok,
            error,
        });
        self.let_go(held);
        for argument in lowered {
            argument.release(&mut self.builder);
        }
        results
            .first()
            .map_or(Lowered::NOTHING, |&result| Lowered::owned(result))
    }

    /// Lowers `FAMILY.OPERATION operands`, written at the byte `at` of the source, which
    /// may raise, as `may_raise` ends it, and returns its result, which the frame owns.
    pub(crate) fn raising(
        &mut self,
        operation: RaisingOperation,
        operands: Vec<Value>,
        at: u32,
    ) -> Lowered {
        let line = self.source.line(at);
        let result = Some(operation.result()).filter(|ty| *ty != Ty::None);
        let results = self.may_raise(result.as_slice(), |ok, error| Terminator::Raising {
            operation,
            operands,
            line,
            ok,
            error,
        });
        results
            .first()
            .map_or(Lowered::NOTHING, |&result| Lowered::owned(result))
    }

    /// Ends the block being built by raising a new exception of the built-in class named
    /// `class` with `message`, at the byte `at` of the source, which propagates.
    pub(crate) fn raise(&mut self, class: &str, message: &str, at: u32) {
        let (raised, _) = self.builder.add_block(&[]);
        self.builder.terminate(Terminator::Raise {
            class: class.to_owned(),
            message: message.to_owned(),
            line: self.source.line(at),
            error: Successor::new(raised, Vec::new()),
        });
        self.builder.switch_to(raised);
        self.propagate();
    }

    /// Ends the block being built with the terminator `make` makes of its two successors:
    /// a new block that takes values of the types `given`, which it returns, and goes on
    /// being built, and a new block where the exception raised propagates.
    fn may_raise(
        &mut self,
        given: &[Ty],
        make: impl FnOnce(Successor, Successor) -> Terminator,
    ) -> Vec<Value> {
        let (returned, results) = self.builder.add_block(given);
        let (raised, _) = self.builder.add_block(&[]);
        self.builder.terminate(make(
            Successor::new(returned, Vec::new()),
            Successor::new(raised, Vec::new()),
        ));
        self.builder.switch_to(raised);
        self.propagate();
        self.builder.switch_to(returned);
        results
    }
}
