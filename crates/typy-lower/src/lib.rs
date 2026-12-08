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
//! let module = typy_lower::lower(&typed, "/home/ada/sum.py", "print(1 + 2)\n");
//! assert!(typy_ir::verify(&module).is_empty());
//! assert!(module.text().contains("int.add %0, %1"));
//! ```
//!
//! # Compatibility
//!
//! The public API is the names this crate root exports, and nothing else. Versions follow
//! semantic versioning: before 1.0 a minor release may change the API, and the changelog
//! says what to use instead.

mod branches;
mod builtins;
mod expressions;
mod functions;
mod loops;
mod lowerer;
mod ownership;
mod variables;

#[cfg(test)]
mod tests;

use typy_check::TypedModule;
use typy_ir::{Module, Terminator, Ty};
use typy_lexer::LineIndex;

use lowerer::{Lowerer, Source};

/// Returns the TyIR of a checked module whose source, at `path`, is `text`: a global for
/// each module variable that holds a value, a function for each of its functions, and its
/// statements as the function `__main__`, which the program's entry calls and which
/// clears the globals when it ends. Each call names the line of `text` it is written
/// on, which a traceback writes with `path`.
#[must_use]
pub fn lower(module: &TypedModule, path: &str, text: &str) -> Module {
    let lines = LineIndex::new(text);
    let source = Source {
        text,
        lines: &lines,
    };
    let mut tyir = Module::new();
    tyir.set_source(path);
    let mut main = Lowerer::new(module, source, "__main__", Ty::None, Vec::new());
    main.module_code = true;
    main.declare(&mut tyir);
    for function in module.functions() {
        tyir.add_function(functions::lower(module, source, function));
    }
    for statement in module.body() {
        main.statement(statement);
    }
    main.clear();
    tyir.add_function(main.builder.finish(Terminator::Return(None)));
    tyir
}
