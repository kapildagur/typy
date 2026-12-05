//! The machine code is built for: x86-64 Linux with musl (ADR-0042), on the baseline
//! processor of the triple, never the build machine's, so a program runs on every
//! x86-64 machine and two builds give the same bytes (NFR-11).

use inkwell::OptimizationLevel;
use inkwell::targets::{
    CodeModel, InitializationConfig, RelocMode, Target, TargetMachine, TargetTriple,
};

use crate::options::Mode;

/// The triple of the host.
const TRIPLE: &str = "x86_64-unknown-linux-musl";

/// The baseline processor of x86-64, which every x86-64 machine runs.
const PROCESSOR: &str = "x86-64";

/// Returns LLVM's machine for the host, generating code as `mode` asks.
///
/// The code is position-independent, so the object links into the static program
/// ADR-0042 makes, and into a dynamic one or a library as well.
pub(crate) fn machine(mode: Mode) -> TargetMachine {
    // LLVM registers a target once, and inkwell holds a lock while it does, so each
    // compilation may ask.
    Target::initialize_x86(&InitializationConfig::default());
    let triple = TargetTriple::create(TRIPLE);
    let target = Target::from_triple(&triple).expect("LLVM is built with x86-64");
    let level = match mode {
        Mode::Debug => OptimizationLevel::None,
        Mode::Release | Mode::ReleaseSmall => OptimizationLevel::Default,
    };
    target
        .create_target_machine(
            &triple,
            PROCESSOR,
            "",
            level,
            RelocMode::PIC,
            CodeModel::Default,
        )
        .expect("LLVM makes a machine for x86-64")
}
