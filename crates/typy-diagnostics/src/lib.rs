//! The diagnostics of TyPy: what is wrong with a program, with a stable code for each of
//! CPython's error classes and each of TyPy's rules, and the text a terminal shows.
//!
//! Every phase of the compiler reports its diagnostics with this crate, which depends on
//! no other crate of TyPy (ADR-0040):
//!
//! ```
//! use typy_diagnostics::{Code, Diagnostic, Help, render};
//!
//! let text = "def area(side):\n    return side ** 2\n";
//! let diagnostic = Diagnostic::error(
//!     Code::MISSING_ANNOTATION,
//!     "parameter 'side' has no type annotation",
//!     9..13,
//! )
//! .with_help(Help::new("TyPy needs the type of every parameter"));
//! assert_eq!(
//!     render(&diagnostic, "area.py", text),
//!     "error[TY2003]: parameter 'side' has no type annotation\n \
//!      --> area.py:1:10\n  |\n1 | def area(side):\n  |          ^^^^\n  |\n  \
//!      = help: TyPy needs the type of every parameter\n"
//! );
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement. A code, once given, keeps its meaning.

mod code;
mod diagnostic;
mod render;

#[cfg(test)]
mod tests;

pub use code::{Code, Family};
pub use diagnostic::{Diagnostic, Help, Label, Severity};
pub use render::render;
