//! The passes run together on a thread of their own: the tables and errors of both, the
//! depth the thread's stack holds, and the caller's thread when no thread can start.

use typy_lexer::Source;
use typy_parser::ast::ModModule;
use typy_parser::{ErrorClass, ParseOptions, parse_module};

use super::{resolve_module, resolve_with_stack};
use crate::tests::dump::dump;
use crate::tests::with_large_stack;
use crate::visit::MAX_DEPTH;

/// Returns the module the parser makes of `text`.
fn parsed(text: &str) -> ModModule {
    let source = Source::new(text).expect("UTF-8 text");
    parse_module(&source, ParseOptions::default())
        .expect("a module the parser accepts")
        .into_module()
}

#[test]
fn a_module_resolves_to_the_tables_cpython_gives_it() {
    let text = "def f():\n    x = 1\n    return [lambda: x for _ in y]\n";
    let tables = resolve_module(&parsed(text)).expect("tables");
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
        ("nonlocal x\n__debug__ = 1\n", "cannot assign to __debug__"),
    ] {
        let error = resolve_module(&parsed(text)).expect_err("a refusal");
        assert_eq!(error.message(), message, "{text:?}");
    }
}

#[test]
fn without_a_thread_of_its_own_the_passes_run_on_the_caller_s_thread() {
    let module = parsed("def f():\n    x = 1\n    return lambda: x\n");
    // No system starts a thread with a stack of 4 EiB.
    assert_eq!(
        resolve_with_stack(&module, 1 << 62),
        resolve_module(&module)
    );
}

#[test]
fn an_expression_as_deep_as_the_limit_resolves_on_the_resolver_s_own_stack() {
    // The trees are parsed and dropped on a large stack, as a drop recurses once for each
    // level; the passes run on the resolver's own thread.
    with_large_stack(|| {
        let chain = |terms: usize| parsed(&format!("x = {}a\n", "a + ".repeat(terms - 1)));
        assert!(resolve_module(&chain(MAX_DEPTH)).is_ok());
        let error = resolve_module(&chain(MAX_DEPTH + 1)).expect_err("a refusal");
        assert_eq!(error.class(), ErrorClass::RecursionError);
    });
}
