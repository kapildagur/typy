//! The symbol table of a module: its tables, the symbols each holds, and their flags and
//! scopes (RES-01), as CPython's `symtable.c` builds them (ADR-0030).

mod block;
mod flags;
mod kind;
mod scope;
mod symbol;
mod symbol_table;

pub(crate) use block::{Block, BlockId, Blocks, Comprehension, Directive, NodeKey};
pub(crate) use flags::Flags;
pub use kind::TableKind;
pub use scope::Scope;
pub use symbol::Symbol;
pub use symbol_table::{SymbolTable, Table};
