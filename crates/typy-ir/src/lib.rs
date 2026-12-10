//! TyIR, the typed intermediate representation of TyPy, in static single assignment
//! form: the functions the lowering makes from the checker's typed tree, the verifier the
//! driver runs before code generation, and the text `--emit=tyir` writes.
//!
//! ```
//! use typy_ir::{
//!     FunctionBuilder, IntBinaryOperation, Module, RaisingOperation, RuntimeFunction,
//!     Successor, Terminator, Ty, verify,
//! };
//!
//! let mut main = FunctionBuilder::new("__main__", Ty::None);
//! let one = main.const_int(1.into());
//! let two = main.int_binary(IntBinaryOperation::Add, one, one);
//! let (written, text) = main.add_block(&[Ty::Str]);
//! let (raised, _) = main.add_block(&[]);
//! main.terminate(Terminator::Raising {
//!     operation: RaisingOperation::StrFromInt,
//!     operands: vec![two],
//!     line: 1,
//!     ok: Successor::new(written, Vec::new()),
//!     error: Successor::new(raised, Vec::new()),
//! });
//! main.switch_to(raised);
//! main.release(two);
//! main.terminate(Terminator::Propagate);
//! main.switch_to(written);
//! main.release(two);
//! main.call_runtime(RuntimeFunction::WriteStdout, vec![text[0]]);
//! main.release(text[0]);
//! let mut module = Module::new();
//! module.add_function(main.finish(Terminator::Return(None)));
//!
//! assert!(verify(&module).is_empty());
//! assert_eq!(
//!     module.text(),
//!     "function @__main__() -> None {\nb0:\n  %0 = const.int 1\n  %1 = int.add %0, %0\n  \
//!      str.from_int %1 line 1, ok b1(), error b2()\nb1(%2: Str):\n  release %1\n  \
//!      call.runtime @typy_write_stdout(%2)\n  release %2\n  return\nb2:\n  release %1\n  \
//!      propagate\n}\n"
//! );
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod builder;
mod instructions;
mod module;
mod operations;
mod text;
mod types;
mod verify;

#[cfg(test)]
mod tests;

pub use builder::FunctionBuilder;
pub use instructions::{Instruction, Successor, Terminator};
pub use module::{Block, Function, Global, Module};
#[allow(
    deprecated,
    reason = "the replaced name keeps working for one minor release, as section 3 says"
)]
pub use operations::IntComparison;
pub use operations::{
    Comparison, FloatBinaryOperation, FloatUnaryOperation, IntBinaryOperation, IntUnaryOperation,
    RaisingOperation, RuntimeFunction,
};
pub use types::{BlockId, Ty, Value};
pub use verify::verify;
