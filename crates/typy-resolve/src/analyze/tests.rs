//! The second pass against CPython 3.15's symbol tables: each rule of the analysis and the
//! inlining of comprehensions, with the dumps CPython gives, written into `tests/`, and the
//! errors of `global` and `nonlocal`, from the error table.

mod scopes;

use typy_lexer::Source;
use typy_parser::{ParseOptions, SyntaxError, parse_module};

use super::analyze;
use crate::table::SymbolTable;
use crate::tests::dump::dump;
use crate::tests::error_cases::{analysis, assert_refused_as_cpython_refuses};
use crate::visit::visit_module;

/// Returns the tables of `text` after both passes, or the first error they raise.
fn analysed(text: &str) -> Result<SymbolTable, SyntaxError> {
    let source = Source::new(text).expect("UTF-8 text");
    let module = parse_module(&source, ParseOptions::default())
        .expect("a module the parser accepts")
        .into_module();
    let (mut blocks, top) = visit_module(&module)?.into_blocks();
    analyze(&mut blocks, top)?;
    Ok(SymbolTable::from_blocks(&blocks, top))
}

/// Returns the dump of the tables of `text`, in the oracle's form.
fn analysed_dump(text: &str) -> String {
    dump(&analysed(text).expect("tables"), text)
}

/// Returns, for each case whose result differs from CPython's, a line that says how.
fn differences<T: PartialEq + std::fmt::Debug>(
    cases: impl Iterator<Item = (&'static str, T, T)>,
) -> Vec<String> {
    cases
        .filter(|(_, expected, actual)| expected != actual)
        .map(|(name, expected, actual)| {
            format!("{name}:\nCPython:\n{expected:?}\nresolver:\n{actual:?}")
        })
        .collect()
}

#[test]
fn a_module_without_names_has_only_its_own_table() {
    assert_eq!(analysed_dump(""), "MODULE 'top' @0\n");
    assert_eq!(analysed_dump("pass\n"), "MODULE 'top' @0\n");
}

#[test]
fn each_declaration_is_refused_as_cpython_s_analysis_refuses_it() {
    assert_refused_as_cpython_refuses(&analysis::CASES, analysed);
}
