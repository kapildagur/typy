//! The passes run together on a thread of their own: the tables and the errors of each,
//! the depth the thread's stack holds, and the caller's thread when no thread can start.

use typy_lexer::Source;
use typy_parser::ast::ModModule;
use typy_parser::{ErrorClass, ParseOptions, SyntaxError, parse_module};

use super::{resolve_module, resolve_with_stack};
use crate::table::SymbolTable;
use crate::tests::dump::dump;
use crate::visit::MAX_DEPTH;

/// Returns the module the parser makes of `text`.
fn parsed(text: &str) -> ModModule {
    let source = Source::new(text).expect("UTF-8 text");
    parse_module(&source, ParseOptions::default())
        .expect("a module the parser accepts")
        .into_module()
}

/// Returns the tables of `text`, or the first error of the passes.
fn resolved(text: &str) -> Result<SymbolTable, SyntaxError> {
    let source = Source::new(text).expect("UTF-8 text");
    resolve_module(&parsed(text), &source)
}

#[test]
fn a_module_resolves_to_the_tables_cpython_gives_it() {
    let text = "def f():\n    x = 1\n    return [lambda: x for _ in y]\n";
    let tables = resolved(text).expect("tables");
    assert_eq!(
        dump(&tables, text),
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 \
         params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    '_' \
         LOCAL DEF_LOCAL|DEF_COMP_ITER\n    'x' CELL DEF_LOCAL\n    'y' GLOBAL_IMPLICIT \
         USE\n    FUNCTION '<lambda>' @3 nested\n      'x' FREE USE\n"
    );
}

#[test]
fn the_error_of_the_earlier_pass_is_returned_whatever_its_line() {
    for (text, message) in [
        ("__debug__ = 1\n", "cannot assign to __debug__"),
        (
            "nonlocal x\n",
            "nonlocal declaration not allowed at module level",
        ),
        ("break\n", "'break' outside loop"),
        ("nonlocal x\n__debug__ = 1\n", "cannot assign to __debug__"),
        (
            "break\nnonlocal x\n",
            "nonlocal declaration not allowed at module level",
        ),
    ] {
        let error = resolved(text).expect_err("a refusal");
        assert_eq!(error.message(), message, "{text:?}");
    }
}

#[test]
fn without_a_thread_of_its_own_the_passes_run_on_the_caller_s_thread() {
    let text = "def f():\n    x = 1\n    return lambda: x\n";
    // No system starts a thread with a stack of 4 EiB.
    assert_eq!(
        resolve_with_stack(&parsed(text), text, 1 << 62),
        resolved(text)
    );
}

#[test]
fn an_expression_as_deep_as_the_limit_resolves_on_the_resolver_s_own_stack() {
    // The test's own thread has a small stack: the parse and the passes run on threads of
    // their own, and the trees drop one expression at a time.
    let chain = |terms: usize| resolved(&format!("x = {}a\n", "a + ".repeat(terms - 1)));
    assert!(chain(MAX_DEPTH).is_ok());
    let error = chain(MAX_DEPTH + 1).expect_err("a refusal");
    assert_eq!(error.class(), ErrorClass::RecursionError);
}
