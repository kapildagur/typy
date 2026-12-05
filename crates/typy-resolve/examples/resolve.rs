//! Resolves a module and prints the scope of each name in each table, then
//! the error of a source CPython's compiler refuses after parsing it.

use typy_lexer::{LineIndex, Source, SourceError};
use typy_parser::{ParseOptions, parse_module};
use typy_resolve::{Symbol, TableKind, resolve_module};

/// Returns what the block of `symbol` does with its name.
fn facts(symbol: &Symbol) -> String {
    let answers = [
        (symbol.is_parameter(), "parameter"),
        (symbol.is_assigned(), "assigned"),
        (symbol.is_nonlocal(), "nonlocal"),
        (symbol.is_referenced(), "referenced"),
    ];
    let facts: Vec<&str> = answers
        .iter()
        .filter(|(answer, _)| *answer)
        .map(|&(_, fact)| fact)
        .collect();
    facts.join(", ")
}

fn main() -> Result<(), SourceError> {
    let text = "\
def counter(start):
    count = start

    def add(step):
        nonlocal count
        count += step
        return count

    return add
";
    let source = Source::new(text)?;
    let module = parse_module(&source, ParseOptions::default())
        .expect("valid Python")
        .into_module();
    let tables = resolve_module(&module, &source).expect("valid names");
    for table in tables.tables() {
        // Each function has an annotation table, empty without annotations.
        if table.kind() == TableKind::Annotation {
            continue;
        }
        println!("{} {}", table.kind().name(), table.name());
        for symbol in table.symbols() {
            println!(
                "  {} {}: {}",
                symbol.name(),
                symbol.scope().name(),
                facts(symbol)
            );
        }
    }

    let text = "def stop():\n    break\n";
    let source = Source::new(text)?;
    let module = parse_module(&source, ParseOptions::default())
        .expect("valid Python")
        .into_module();
    let error = resolve_module(&module, &source).expect_err("refused");
    let span = error.place().expect("a place");
    let start = LineIndex::new(text).position(text, span.start());
    println!(
        "{}: {} (line {}, offset {})",
        error.class().name(),
        error.message(),
        start.line,
        start.column + 1
    );
    Ok(())
}
