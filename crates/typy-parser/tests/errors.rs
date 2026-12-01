//! The parser reports each error of the table with CPython 3.15's class, message and place.

#[path = "support/error_cases.rs"]
mod error_cases;
#[path = "support/place.rs"]
mod place;

use typy_lexer::Source;
use typy_parser::{ParseOptions, parse_module};

#[test]
fn each_case_is_reported_as_cpython_reports_it() {
    let mut mismatches = Vec::new();
    for case in error_cases::cases() {
        let source = Source::new(&case.source).expect("a source within the limits");
        let options = ParseOptions::default().with_type_comments(case.type_comments);
        let Err(error) = parse_module(&source, options) else {
            mismatches.push(format!(
                "{:?}: parsed, expected {} {:?}",
                case.source, case.class, case.message
            ));
            continue;
        };
        let actual = place::cpython_place(&source, &error);
        let same_place = place::same_place(&source, &error, case.place.map(i64::from));
        if error.class().name() != case.class || error.message() != case.message || !same_place {
            mismatches.push(format!(
                "{:?}\n    table:  {} {:?} {:?}\n    parser: {} {:?} {actual:?}",
                case.source,
                case.class,
                case.message,
                case.place,
                error.class().name(),
                error.message(),
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} cases differ:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

#[test]
fn a_chain_of_any_length_parses_and_its_tree_drops_on_a_small_stack() {
    let text = format!("x = {}a\n", "a + ".repeat(99_999));
    let source = Source::new(&text).expect("a source within the limits");
    let parsed = parse_module(&source, ParseOptions::default()).expect("a module");
    // The parse runs on a thread of its own; the tree drops on one of 256 KiB.
    std::thread::Builder::new()
        .stack_size(256 << 10)
        .spawn(move || drop(parsed))
        .expect("a thread")
        .join()
        .expect("no panic");
}

#[test]
fn sources_as_deep_as_cpython_accepts_parse() {
    for text in [
        format!("{}1\n", "-".repeat(5967)),
        format!("{}x\n", "not ".repeat(5968)),
        format!("{}0\n", "lambda: ".repeat(2983)),
        format!("{}c\n", "a if b else ".repeat(2984)),
        format!("{}b\n", "a ** ".repeat(2984)),
        format!("{}1{}\n", "(".repeat(200), ")".repeat(200)),
    ] {
        let source = Source::new(&text).expect("a source within the limits");
        assert!(
            parse_module(&source, ParseOptions::default()).is_ok(),
            "{text:.40}"
        );
    }
}
