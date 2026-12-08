//! The code generator of TyPy: the LLVM IR of a TyIR module, optimised for a mode, and
//! its object file, assembly or LLVM IR text for x86-64 Linux, which `typy-build` links
//! with the runtime into a program.
//!
//! ```
//! use typy_codegen::{Emit, Mode, compile};
//! use typy_ir::{FunctionBuilder, Module, RuntimeFunction, Terminator, Ty};
//!
//! let mut main = FunctionBuilder::new("__main__", Ty::None);
//! let text = main.const_str("Hello\n");
//! main.call_runtime(RuntimeFunction::WriteStdout, vec![text]);
//! let mut module = Module::new();
//! module.add_function(main.finish(Terminator::Return(None)));
//!
//! let object = compile(&module, Mode::Release, Emit::Object);
//! assert!(object.starts_with(b"\x7fELF"));
//! let ir = String::from_utf8(compile(&module, Mode::Release, Emit::LlvmIr)).unwrap();
//! assert!(ir.contains("call void @typy_write_stdout("));
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod emit;
mod entry;
mod functions;
mod generator;
mod instructions;
mod layout;
mod options;
mod runtime;
mod target;

#[cfg(test)]
mod tests;

use inkwell::context::Context;
use typy_ir::Module;

use crate::generator::Generator;

pub use options::{Emit, Mode};

/// Returns the object file of `module` for x86-64 Linux, optimised as `mode` asks, or its
/// assembly or LLVM IR as text, as `emit` asks. A module with a function `__main__` gets
/// the program's `main`, which runs it.
///
/// `module` is one `typy_ir::verify` accepts.
///
/// # Panics
///
/// Panics with LLVM's message when LLVM refuses the code, an internal error of TyPy's.
#[must_use]
pub fn compile(module: &Module, mode: Mode, emit: Emit) -> Vec<u8> {
    let context = Context::create();
    let machine = target::machine(mode);
    let mut generator = Generator::new(&context, &machine, mode);
    module.source().clone_into(&mut generator.source);
    for global in module.globals() {
        generator.add_global(global.name(), global.ty());
    }
    for function in module.functions() {
        functions::declare(&generator, function);
    }
    for function in module.functions() {
        functions::define(&mut generator, function);
    }
    if let Some(program) = generator.module.get_function("typy.__main__") {
        entry::define(&mut generator, program);
    }
    emit::emit(&generator.module, &machine, mode, emit)
}
