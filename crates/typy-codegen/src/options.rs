//! What a compilation is asked for: the mode, which sets how LLVM optimises, and what
//! it emits.

/// The mode of a build (CLI-05): how LLVM optimises the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// No optimisation, `-O0`, the default of `typy build`.
    Debug,
    /// LLVM's default pipeline for speed, `-O2`.
    Release,
    /// LLVM's default pipeline for size, `-Oz`.
    ReleaseSmall,
}

/// What a compilation returns (CLI-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Emit {
    /// An object file, ELF for Linux.
    Object,
    /// The assembly, as text.
    Assembly,
    /// The LLVM IR, as text.
    LlvmIr,
}
