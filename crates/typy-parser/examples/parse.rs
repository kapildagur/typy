//! Parses a module and prints its statements, then the error of an
//! invalid source.

use typy_lexer::{LineIndex, Source, SourceError};
use typy_parser::{ParseOptions, ast, parse_module};

fn main() -> Result<(), SourceError> {
    let text = "def area(side: float) -> float:\n    return side ** 2\n\n\
                print(area(3.0))\n";
    let source = Source::new(text)?;
    let parsed = parse_module(&source, ParseOptions::default())
        .expect("valid Python");
    for statement in &parsed.module().body {
        let summary = match statement {
            ast::Stmt::FunctionDef(function) => {
                format!(
                    "def {}, {} parameter",
                    function.name,
                    function.args.args.len()
                )
            }
            ast::Stmt::Expr(expression) => {
                format!(
                    "expression {}",
                    source.slice(expression.value.span())
                )
            }
            _ => "another statement".to_owned(),
        };
        let start =
            LineIndex::new(text).position(text, statement.span().start());
        println!("line {}: {summary}", start.line);
    }

    let text = "if ready\n    start()\n";
    let source = Source::new(text)?;
    let error = parse_module(&source, ParseOptions::default())
        .expect_err("invalid");
    // Every error of the parser has a place.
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
