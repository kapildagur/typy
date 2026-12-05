//! The linking of TyPy programs: the TyPy home, which holds the runtime's archive, and the
//! link of a compiled object file with it into a program, through musl's linker driver,
//! `musl-gcc`.
//!
//! ```no_run
//! use std::path::Path;
//!
//! use typy_build::{Home, Symbols, link};
//!
//! # fn main() -> Result<(), typy_build::BuildError> {
//! # let object = Vec::new();
//! let home = Home::locate()?;
//! link(&home, &object, Path::new("hello"), Symbols::Keep)?;
//! # Ok(())
//! # }
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod error;
mod home;
mod link;

pub use error::BuildError;
pub use home::Home;
pub use link::{Symbols, link};
