//! The resolver of TyPy: CPython's symbol table of a module, and the errors CPython's
//! compiler finds after parsing it.
//!
//! The resolver ports CPython 3.15.2's `symtable.c` (ADR-0030) and the checks of its code
//! generator (ADR-0031). A private name used inside a class is mangled as CPython mangles
//! it:
//!
//! ```
//! use typy_resolve::mangle;
//!
//! assert_eq!(mangle("Account", "__balance"), "_Account__balance");
//! assert_eq!(mangle("Account", "__init__"), "__init__");
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod analyze;
mod checks;
mod mangle;
mod resolve;
mod table;
mod tree;
mod visit;

#[cfg(test)]
mod tests;

pub use mangle::mangle;
pub use resolve::resolve_module;
pub use table::{Flags, Scope, Symbol, SymbolTable, Table, TableKind};
