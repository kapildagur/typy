//! The state of a lowering: the module's types, variables and functions, and the
//! function being built, with the value of each of its locals and how it ends.

use typy_check::{Function, Variable};
use typy_ir::{BlockId, FunctionBuilder, RuntimeFunction, Ty};

use crate::ownership::Lowered;
use typy_types::{TypeId, TypeTable};

/// The TyIR type of each class a value of TyIR holds.
const REPRESENTATIONS: [(&str, Ty); 4] = [
    ("int", Ty::Int),
    ("bool", Ty::Bool),
    ("str", Ty::Str),
    ("NoneType", Ty::None),
];

/// Returns the TyIR type of a value of `ty`, of `types`, a class the checker lets a
/// variable, a parameter or a result hold.
pub(crate) fn representation(types: &TypeTable, ty: TypeId) -> Ty {
    let class = types
        .class_of(ty)
        .expect("a variable holds a value of one class");
    let name = types.class(class).name();
    let (_, representation) = REPRESENTATIONS
        .iter()
        .find(|(held, _)| *held == name)
        .expect("the checker lets a variable hold only these classes");
    representation.clone()
}

/// The state of a lowering.
pub(crate) struct Lowerer<'module> {
    pub(crate) types: &'module TypeTable,
    pub(crate) variables: &'module [Variable],
    pub(crate) functions: &'module [Function],
    pub(crate) builder: FunctionBuilder,
    pub(crate) locals: Vec<Lowered>,
    pub(crate) local_types: Vec<Ty>,
    pub(crate) loops: Vec<Loop>,
}

/// A loop being lowered: the block its test is in, the locals its body assigns, which
/// that block takes as its parameters, in order, and the block each `break` leaves
/// through, with the locals there; the number of locals that outlive the loop, and for a
/// `for`, the slot of its counter, followed by those of its stop and its step.
pub(crate) struct Loop {
    pub(crate) header: BlockId,
    pub(crate) carried: Vec<usize>,
    pub(crate) breaks: Vec<(BlockId, Vec<Lowered>)>,
    pub(crate) kept: usize,
    pub(crate) counter: Option<usize>,
}

impl<'module> Lowerer<'module> {
    /// Returns the lowering of a function of `module` named `name`, which returns a value
    /// of `returns` and has a local of each of the types `locals`.
    pub(crate) fn new(
        module: &'module typy_check::TypedModule,
        name: &str,
        returns: Ty,
        locals: Vec<Ty>,
    ) -> Self {
        Self {
            types: module.types(),
            variables: module.variables(),
            functions: module.functions(),
            builder: FunctionBuilder::new(name, returns),
            locals: vec![Lowered::NOTHING; locals.len()],
            local_types: locals,
            loops: Vec::new(),
        }
    }

    /// Returns the TyIR type of a value of `ty`, a class the checker lets a variable hold.
    pub(crate) fn representation(&self, ty: TypeId) -> Ty {
        representation(self.types, ty)
    }

    /// Writes the constant `text` to standard output.
    pub(crate) fn write(&mut self, text: &str) {
        let text = self.builder.const_str(text);
        self.builder
            .call_runtime(RuntimeFunction::WriteStdout, vec![text]);
    }
}
