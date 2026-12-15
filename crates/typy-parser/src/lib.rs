//! The parser of TyPy: Python 3.15 source to the syntax tree of CPython's `ast` module.
//!
//! The parser is generated from CPython 3.15.2's grammar with its actions in Rust
//! (ADR-0026), and its tree from CPython's `Python.asdl` (ADR-0027), with the same nodes
//! and fields as `ast`, each placed by the `Span` of its bytes. A source CPython refuses
//! gives the first error CPython reports, with its message, class and place (ADR-0028).
//!
//! ```
//! use typy_lexer::Source;
//! use typy_parser::{ParseOptions, ast, parse_module};
//!
//! let source = Source::new("area = side ** 2\n")?;
//! let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
//! assert!(matches!(parsed.module().body[0], ast::Stmt::Assign(_)));
//!
//! let error = parse_module(&Source::new("area = = 2\n")?, ParseOptions::default())
//!     .expect_err("invalid Python");
//! assert_eq!(error.message(), "invalid syntax");
//! # Ok::<(), typy_lexer::SourceError>(())
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod actions;
pub mod ast;
mod dump;
mod engine;
mod errors;
mod parse;
mod tokens;

#[cfg(test)]
mod tests;

pub use dump::dump;
pub use errors::{ErrorClass, SyntaxError};
pub use parse::{ParseOptions, Parsed, parse_module};
