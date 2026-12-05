//! The standard library TyPy provides, as typed Python (ADR-0039): the stub of the
//! built-ins, which `typy-check` reads for the classes, methods and functions a program
//! may use.
//!
//! ```
//! assert!(typy_stdlib::BUILTINS.contains("def print("));
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead.

/// The text of `builtins.pyi`: the built-in classes, with their methods, and functions.
pub const BUILTINS: &str = include_str!("../stubs/builtins.pyi");
