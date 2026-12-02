//! `resolve_module` reports each error of the table with CPython 3.15's class, message and
//! place, the first of its passes' errors, and accepts each source CPython compiles.

#[path = "support/error_cases.rs"]
mod error_cases;
#[path = "support/place.rs"]
mod place;

use typy_lexer::Source;
use typy_parser::{ParseOptions, SyntaxError, parse_module};
use typy_resolve::{SymbolTable, resolve_module};

use error_cases::{ACCEPTED, ERRORS, assert_accepted, assert_refused_as_cpython_refuses};

/// Returns the tables of `text` after parsing and resolving, or the first error.
fn resolved(text: &str) -> Result<SymbolTable, SyntaxError> {
    let source = Source::new(text).expect("a source within the limits");
    let module = parse_module(&source, ParseOptions::default())
        .expect("a module the parser accepts")
        .into_module();
    resolve_module(&module, &source)
}

#[test]
fn each_case_is_refused_as_cpython_s_compiler_refuses_it() {
    for cases in ERRORS {
        assert_refused_as_cpython_refuses(cases, resolved);
    }
}

#[test]
fn each_source_cpython_compiles_resolves() {
    for cases in ACCEPTED {
        assert_accepted(cases, resolved);
    }
}
