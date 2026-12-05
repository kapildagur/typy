//! The state of a lowering: the module's types and variables, and the function being
//! built.

use typy_check::Variable;
use typy_ir::{FunctionBuilder, RuntimeFunction, Ty};
use typy_types::{TypeId, TypeTable};

/// The TyIR type of each class a value of TyIR holds.
const REPRESENTATIONS: [(&str, Ty); 3] =
    [("int", Ty::Int), ("str", Ty::Str), ("NoneType", Ty::None)];

/// The state of a lowering.
pub(crate) struct Lowerer<'module> {
    pub(crate) types: &'module TypeTable,
    pub(crate) variables: &'module [Variable],
    pub(crate) builder: FunctionBuilder,
}

impl Lowerer<'_> {
    /// Returns the TyIR type of a value of `ty`, a class the checker lets a variable hold.
    pub(crate) fn representation(&self, ty: TypeId) -> Ty {
        let class = self
            .types
            .class_of(ty)
            .expect("a variable holds a value of one class");
        let name = self.types.class(class).name();
        let (_, representation) = REPRESENTATIONS
            .iter()
            .find(|(held, _)| *held == name)
            .expect("the checker lets a variable hold only these classes");
        representation.clone()
    }

    /// Writes the constant `text` to standard output.
    pub(crate) fn write(&mut self, text: &str) {
        let text = self.builder.const_str(text);
        self.builder
            .call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    }
}
