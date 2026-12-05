//! LLVM's pipeline for the mode, and the object file, assembly or LLVM IR it ends with.

use inkwell::module::Module;
use inkwell::passes::PassBuilderOptions;
use inkwell::targets::{FileType, TargetMachine};

use crate::options::{Emit, Mode};

/// Optimises `module` as `mode` asks and returns what `emit` asks for.
///
/// LLVM refusing the module is an internal error of TyPy's, so it panics with LLVM's
/// message, which the driver reports as `TY9000`.
pub(crate) fn emit(
    module: &Module<'_>,
    machine: &TargetMachine,
    mode: Mode,
    emit: Emit,
) -> Vec<u8> {
    module
        .verify()
        .expect("the code generator makes valid LLVM IR");
    let pipeline = match mode {
        Mode::Debug => "default<O0>",
        Mode::Release => "default<O2>",
        Mode::ReleaseSmall => "default<Oz>",
    };
    module
        .run_passes(pipeline, machine, PassBuilderOptions::create())
        .expect("LLVM runs its default pipelines");
    let file = match emit {
        Emit::LlvmIr => return module.print_to_string().to_bytes().to_vec(),
        Emit::Assembly => FileType::Assembly,
        Emit::Object => FileType::Object,
    };
    machine
        .write_to_memory_buffer(module, file)
        .expect("LLVM writes code for x86-64")
        .as_slice()
        .to_vec()
}
