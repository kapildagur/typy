//! The state of a lowering: the module's types, and the function being built.

use typy_ir::{FunctionBuilder, RuntimeFunction};
use typy_types::TypeTable;

/// The state of a lowering.
pub(crate) struct Lowerer<'module> {
    pub(crate) types: &'module TypeTable,
    pub(crate) builder: FunctionBuilder,
}

impl Lowerer<'_> {
    /// Writes the constant `text` to standard output.
    pub(crate) fn write(&mut self, text: &str) {
        let text = self.builder.const_str(text);
        self.builder
            .call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    }
}
