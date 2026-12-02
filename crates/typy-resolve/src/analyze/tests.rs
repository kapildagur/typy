//! The second pass against CPython 3.15's symbol tables: each rule of the analysis, the
//! inlining of comprehensions, and the errors of `global` and `nonlocal`, with the dumps
//! and errors CPython gives, written into the tables of `tests/`.

mod errors;
mod scopes;

use typy_lexer::Source;
use typy_parser::{ParseOptions, SyntaxError, parse_module};

use super::analyze;
use crate::table::SymbolTable;
use crate::tests::dump::dump;
use crate::tests::place::place;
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

/// Returns the message of the error the passes raise for `text`, and its place as
/// CPython gives it.
fn analysis_error(text: &str) -> (String, [i64; 4]) {
    let error = analysed(text).expect_err("a refusal");
    let span = error.place().expect("the passes place these errors");
    (error.message().to_owned(), place(text, span))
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
