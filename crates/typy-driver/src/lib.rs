//! The driver of TyPy: the phases of the compiler run in order for a request, from
//! reading the source to writing the form of the stage it asks for or linking the
//! program, with every diagnostic they report.
//!
//! ```no_run
//! use std::path::Path;
//!
//! use typy_driver::{Request, Stage, Status, run};
//!
//! let request = Request::new(Path::new("hello.py"), Stage::Program);
//! let outcome = run(&request);
//! for diagnostic in outcome.diagnostics() {
//!     eprint!("{}", typy_diagnostics::render(diagnostic, "hello.py", outcome.text()));
//! }
//! assert_eq!(outcome.status(), Status::Success);
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead. A name that is replaced keeps working for one minor release
//! and is marked deprecated with its replacement.

mod diagnostics;
mod outcome;
mod outputs;
mod phases;
mod request;
mod source;

#[cfg(test)]
mod tests;

pub use outcome::{Outcome, Status};
pub use request::{Request, Stage};
pub use typy_codegen::Mode;

/// Runs the phases `request` asks for and returns the source as read and every
/// diagnostic. A panic in a phase is `TY9000`, so a run always ends with an outcome.
#[must_use]
pub fn run(request: &Request) -> Outcome {
    match source::read(request.source()) {
        Ok(text) => {
            let diagnostics = phases::run(request, &text);
            Outcome { text, diagnostics }
        }
        Err((text, refused)) => Outcome {
            text,
            diagnostics: vec![refused],
        },
    }
}
