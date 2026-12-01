//! The depth of expression the resolver holds on its own thread, in the build the tests
//! run in: `make test-int` runs it in a release build. The resolver's design sets the
//! limit at 50,000 levels, deeper than any CPython build compiles.

use typy_lexer::Source;
use typy_parser::{ErrorClass, ParseOptions, parse_module};
use typy_resolve::resolve_module;

/// The deepest expression the resolver walks, its `MAX_DEPTH`.
const LIMIT: usize = 50_000;

/// Returns the result of resolving an assignment of a chain of `terms` additions.
fn resolve_chain(terms: usize) -> Result<(), ErrorClass> {
    let text = format!("x = {}a\n", "a + ".repeat(terms - 1));
    let source = Source::new(&text).expect("UTF-8 text");
    let module = parse_module(&source, ParseOptions::default())
        .expect("a module the parser accepts")
        .into_module();
    resolve_module(&module)
        .map(drop)
        .map_err(|error| error.class())
}

#[test]
fn an_expression_as_deep_as_the_limit_resolves_and_a_deeper_one_is_refused() {
    // The trees are parsed and dropped on a large stack, as a drop recurses once for each
    // level; the passes run on the resolver's own thread.
    let results = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(|| [resolve_chain(LIMIT), resolve_chain(LIMIT + 1)])
        .expect("a thread")
        .join()
        .expect("no panic");
    assert_eq!(results, [Ok(()), Err(ErrorClass::RecursionError)]);
}
