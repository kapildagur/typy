//! The lowering of TyPy: the checker's typed tree into TyIR, with each reference count
//! explicit, in the order Python evaluates the program.
//!
//! ```
//! use typy_check::{Builtins, check_module};
//! use typy_lexer::Source;
//! use typy_parser::{ParseOptions, parse_module};
//! use typy_resolve::resolve_module;
//!
//! let source = Source::new("print(1 + 2)\n").expect("a source");
//! let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
//! let table = resolve_module(parsed.module(), &source).expect("names CPython resolves");
//! let builtins = Builtins::load().expect("the stubs TyPy ships");
//! let typed = check_module(parsed.module(), &table, &builtins).expect("a program TyPy accepts");
//! let module = typy_lower::lower(&typed);
//! assert!(typy_ir::verify(&module).is_empty());
//! assert!(module.text().contains("int.add %0, %1"));
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead.

mod builtins;
mod expressions;
mod lowerer;
mod ownership;
mod variables;

#[cfg(test)]
mod tests;

use typy_check::TypedModule;
use typy_ir::{FunctionBuilder, Module, Terminator, Ty};

use lowerer::Lowerer;

/// Returns the TyIR of a checked module: a global for each module variable that holds a
/// value, and its statements as the function `__main__`, which the program's entry calls
/// and which clears the globals when it ends.
#[must_use]
pub fn lower(module: &TypedModule) -> Module {
    let mut lowerer = Lowerer {
        types: module.types(),
        variables: module.variables(),
        builder: FunctionBuilder::new("__main__", Ty::None),
    };
    let mut tyir = Module::new();
    lowerer.declare(&mut tyir);
    for statement in module.body() {
        lowerer.statement(statement);
    }
    lowerer.clear();
    tyir.add_function(lowerer.builder.finish(Terminator::Return(None)));
    tyir
}
