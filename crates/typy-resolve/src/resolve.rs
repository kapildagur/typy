//! The resolver's entry point: the passes in order, on a thread whose stack holds the
//! deepest tree they walk.

#[cfg(test)]
mod tests;

use typy_parser::SyntaxError;
use typy_parser::ast::ModModule;

use crate::analyze::analyze;
use crate::table::SymbolTable;
use crate::visit::visit_module;

/// The stack of the thread the passes run on in a release build. An expression
/// `MAX_DEPTH` levels deep takes between 4 and 8 MiB, so this holds it eight times over. It
/// is address space; only the pages the walk touches take memory.
#[cfg(not(debug_assertions))]
const RESOLVER_STACK: usize = 64 << 20;

/// The stack of the thread the passes run on in a debug build, whose frames are larger: an
/// expression `MAX_DEPTH` levels deep takes between 384 and 448 MiB.
#[cfg(debug_assertions)]
const RESOLVER_STACK: usize = 1 << 30;

/// Returns the symbol table of a module the parser accepted, or the first error CPython's
/// compiler raises after parsing it (RES-01, RES-02).
///
/// # Errors
///
/// Returns the `SyntaxError` CPython raises first, with its message, class and place:
/// such as a `nonlocal` with no binding, or `__debug__` assigned to.
///
/// ```
/// use typy_lexer::Source;
/// use typy_parser::{ParseOptions, parse_module};
/// use typy_resolve::{Scope, resolve_module};
///
/// let source = Source::new("def f():\n    x = 1\n    return lambda: x\n").expect("UTF-8");
/// let parsed = parse_module(&source, ParseOptions::default()).expect("a module");
/// let table = resolve_module(&parsed.into_module()).expect("a table");
/// // The module holds `f`'s annotation scope, then `f`.
/// let f = &table.module().children()[1];
/// assert_eq!(f.symbol("x").expect("x").scope(), Scope::Cell);
/// ```
pub fn resolve_module(module: &ModModule) -> Result<SymbolTable, SyntaxError> {
    resolve_with_stack(module, RESOLVER_STACK)
}

/// Resolves `module` on a thread with a stack of `stack` bytes, or, when that thread
/// cannot be started, on the caller's thread, whose stack may hold less depth.
fn resolve_with_stack(module: &ModModule, stack: usize) -> Result<SymbolTable, SyntaxError> {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .name("typy-resolve".to_owned())
            .stack_size(stack)
            .spawn_scoped(scope, || resolve_here(module));
        match thread {
            // A panic of the passes was reported on their thread; it ends the caller too.
            Ok(thread) => thread.join().expect("the passes do not panic"),
            Err(_) => resolve_here(module),
        }
    })
}

/// Runs the passes on the current thread.
fn resolve_here(module: &ModModule) -> Result<SymbolTable, SyntaxError> {
    let (mut blocks, top) = visit_module(module)?.into_blocks();
    analyze(&mut blocks, top)?;
    Ok(SymbolTable::from_blocks(&blocks, top))
}
