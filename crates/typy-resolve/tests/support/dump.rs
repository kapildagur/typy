//! A dump of a module's symbol tables in the form `tests/oracle/cpython_symtable.py` writes,
//! so the resolver's tables compare with CPython's as text. The module that includes this
//! file imports `Symbol`, `SymbolTable` and `Table`.

use std::fmt::Write as _;

use typy_lexer::LineIndex;

use super::{Symbol, SymbolTable, Table};

/// A question a symbol answers, such as `Symbol::is_parameter`.
pub(crate) type Question = fn(&Symbol) -> bool;

/// Each question a symbol answers, with the name of the flag of CPython's it answers for,
/// in the order of the flag's bit, as the oracle writes the flags of a symbol.
pub(crate) const FLAGS: [(&str, Question); 11] = [
    ("DEF_GLOBAL", Symbol::is_declared_global),
    ("DEF_LOCAL", Symbol::is_assigned),
    ("DEF_PARAM", Symbol::is_parameter),
    ("DEF_NONLOCAL", Symbol::is_nonlocal),
    ("USE", Symbol::is_referenced),
    ("DEF_FREE_CLASS", Symbol::is_free_in_class),
    ("DEF_IMPORT", Symbol::is_imported),
    ("DEF_ANNOT", Symbol::is_annotated),
    ("DEF_COMP_ITER", Symbol::is_comprehension_variable),
    ("DEF_TYPE_PARAM", Symbol::is_type_parameter),
    ("DEF_COMP_CELL", Symbol::is_comprehension_cell),
];

/// Returns the dump of `tables`, the tables of the source `text`: a line for each table,
/// its kind, name, line, whether it is nested and its parameters, then a line for each of
/// its symbols, its name, scope and flags, then its children, each level two spaces in.
pub(crate) fn dump(tables: &SymbolTable, text: &str) -> String {
    let lines = LineIndex::new(text);
    let mut out = String::new();
    dump_table(tables.module(), text, &lines, 0, &mut out);
    out
}

/// Writes a table, its symbols and its children, `depth` levels in.
fn dump_table(table: &Table, text: &str, lines: &LineIndex, depth: usize, out: &mut String) {
    // CPython gives the module line 0.
    let line = table
        .start()
        .map_or(0, |start| lines.position(text, start).line);
    let indent = "  ".repeat(depth);
    write!(
        out,
        "{indent}{} {} @{line}",
        table.kind().name(),
        quoted(table.name())
    )
    .expect("a string takes any text");
    if table.is_nested() {
        out.push_str(" nested");
    }
    if !table.parameters().is_empty() {
        let parameters: Vec<String> = table.parameters().iter().map(|name| quoted(name)).collect();
        write!(out, " params({})", parameters.join(",")).expect("a string takes any text");
    }
    out.push('\n');
    for symbol in table.symbols() {
        writeln!(
            out,
            "{indent}  {} {} {}",
            quoted(symbol.name()),
            symbol.scope().name(),
            flag_names(symbol)
        )
        .expect("a string takes any text");
    }
    for child in table.children() {
        dump_table(child, text, lines, depth + 1, out);
    }
}

/// Returns the names of the flags of `symbol`, joined by `|`, or `-` for none.
fn flag_names(symbol: &Symbol) -> String {
    let names: Vec<&str> = FLAGS
        .iter()
        .filter(|(_, answers)| answers(symbol))
        .map(|&(name, _)| name)
        .collect();
    if names.is_empty() {
        "-".to_owned()
    } else {
        names.join("|")
    }
}

/// Returns `text` in single quotes, each character outside printable ASCII, a quote and a
/// backslash written as `\u{hex}`, as the oracle quotes it.
fn quoted(text: &str) -> String {
    let mut out = String::from("'");
    for character in text.chars() {
        if (' '..='~').contains(&character) && character != '\'' && character != '\\' {
            out.push(character);
        } else {
            write!(out, "\\u{{{:x}}}", u32::from(character)).expect("a string takes any text");
        }
    }
    out.push('\'');
    out
}
