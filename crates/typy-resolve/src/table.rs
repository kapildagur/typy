//! The symbol table of a module: its tables, the symbols each holds, and their flags and
//! scopes (RES-01), as CPython's `symtable.c` builds them (ADR-0030).

mod flags;
mod scope;

pub use flags::Flags;
pub use scope::Scope;
