//! The resolver's entry point: the passes in order, on a thread whose stack holds the
//! deepest tree they walk.

#[cfg(test)]
mod tests;

use typy_lexer::Source;
use typy_parser::SyntaxError;
use typy_parser::ast::ModModule;

use crate::analyze::analyze;
use crate::checks::check_module;
use crate::table::SymbolTable;
use crate::visit::visit_module;

/// The stack of the thread the passes run on in a release build. An expression
/// `MAX_DEPTH` levels deep takes between 8 and 16 MiB, so this holds it four times over. It
/// is address space; only the pages the walk touches take memory.
#[cfg(not(debug_assertions))]
const RESOLVER_STACK: usize = 64 << 20;

/// The stack of the thread the passes run on in a debug build, whose frames are larger: an
/// expression `MAX_DEPTH` levels deep takes at most 448 MiB.
#[cfg(debug_assertions)]
const RESOLVER_STACK: usize = 1 << 30;

/// Returns the symbol table of a module the parser accepted from `source`, or the first
/// error CPython's compiler raises after parsing it (RES-01, RES-02, RES-04, RES-05). The
/// source places a few errors as CPython places them, by their lines.
///
/// # Errors
///
/// Returns the `SyntaxError` CPython raises first, with its message, class and place:
/// such as a `nonlocal` with no binding, `__debug__` assigned to, or `break` outside a
/// loop.
///
/// ```
/// use typy_lexer::Source;
/// use typy_parser::{ParseOptions, parse_module};
/// use typy_resolve::{Scope, resolve_module};
///
/// let source = Source::new("def f():\n    x = 1\n    return lambda: x\n").expect("UTF-8");
/// let parsed = parse_module(&source, ParseOptions::default()).expect("a module");
/// let table = resolve_module(&parsed.into_module(), &source).expect("a table");
/// // The module holds `f`'s annotation scope, then `f`.
/// let f = &table.module().children()[1];
/// assert_eq!(f.symbol("x").expect("x").scope(), Scope::Cell);
/// ```
pub fn resolve_module(module: &ModModule, source: &Source<'_>) -> Result<SymbolTable, SyntaxError> {
    resolve_with_stack(module, source.text(), RESOLVER_STACK)
}

/// Resolves `module` on a thread with a stack of `stack` bytes, or, when that thread
/// cannot be started, on the caller's thread, whose stack may hold less depth.
fn resolve_with_stack(
    module: &ModModule,
    text: &str,
    stack: usize,
) -> Result<SymbolTable, SyntaxError> {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new()
            .name("typy-resolve".to_owned())
            .stack_size(stack)
            .spawn_scoped(scope, || resolve_here(module, text));
        match thread {
            // A panic of the passes was reported on their thread; it ends the caller too.
            Ok(thread) => thread.join().expect("the passes do not panic"),
            Err(_) => resolve_here(module, text),
        }
    })
}

/// Runs the passes on the current thread: the symbol table's two, then the checks of the
/// code generator.
fn resolve_here(module: &ModModule, text: &str) -> Result<SymbolTable, SyntaxError> {
    let visitor = visit_module(module)?;
    let future_annotations = visitor.future_annotations();
    let (mut blocks, top) = visitor.into_blocks();
    analyze(&mut blocks, top)?;
    check_module(module, &blocks, text, future_annotations)?;
    Ok(SymbolTable::from_blocks(&blocks, top))
}
