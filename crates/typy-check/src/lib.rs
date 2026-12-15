//! The type checker of TyPy: the type of each expression of a module, from the built-ins
//! of `typy-stdlib`'s stubs and the program's annotations, and the programs it refuses.
//!
//! The built-ins are classes like any other, read from typed Python (ADR-0039):
//!
//! ```
//! use typy_check::Builtins;
//!
//! let builtins = Builtins::load().expect("the stubs TyPy ships");
//! let int = builtins.class("int").expect("a built-in class");
//! let (_, add) = builtins.types().method(int, "__add__").expect("a method of int");
//! assert_eq!(builtins.types().display_signature(&add[0]), "(self: int, value: int, /) -> int");
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod annotations;
mod builtins;
mod expressions;
mod functions;
mod module_name;
mod order;
mod planned;
mod program;
mod statements;
mod typed;
mod variables;

#[cfg(test)]
mod tests;

pub use builtins::Builtins;
pub use program::check_module;
pub use typed::{
    Callee, Constant, Expr, ExprKind, Fill, Function, Link, MethodRef, Stmt, Target, TypedModule,
    Variable,
};
