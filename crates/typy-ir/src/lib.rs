//! TyIR, the typed intermediate representation of TyPy, in static single assignment
//! form: the functions the lowering makes from the checker's typed tree, the verifier the
//! driver runs before code generation, and the text `--emit=tyir` writes.
//!
//! ```
//! use typy_ir::{FunctionBuilder, IntBinaryOperation, Module, RuntimeFunction, Terminator, Ty, verify};
//!
//! let mut main = FunctionBuilder::new("__main__", Ty::None);
//! let one = main.const_int(1.into());
//! let two = main.int_binary(IntBinaryOperation::Add, one, one);
//! let text = main.str_from_int(two);
//! main.call_runtime(RuntimeFunction::WriteStdout, vec![text]);
//! main.release(text);
//! main.release(two);
//! let mut module = Module::new();
//! module.add_function(main.finish(Terminator::Return(None)));
//!
//! assert!(verify(&module).is_empty());
//! assert_eq!(
//!     module.text(),
//!     "function @__main__() -> None {\nb0:\n  %0 = const.int 1\n  %1 = int.add %0, %0\n  \
//!      %2 = str.from_int %1\n  call.runtime @typy_write_stdout(%2)\n  release %2\n  \
//!      release %1\n  return\n}\n"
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
    Comparison, IntBinaryOperation, IntUnaryOperation, RaisingOperation, RuntimeFunction,
};
pub use types::{BlockId, Ty, Value};
pub use verify::verify;
