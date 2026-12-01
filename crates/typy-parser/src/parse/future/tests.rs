use typy_lexer::Source;

use crate::parse::{ParseOptions, parse_module};

fn parses(text: &str) -> bool {
    let source = Source::new(text).expect("a source");
    parse_module(&source, ParseOptions::default()).is_ok()
}

#[test]
fn each_feature_cpython_knows_is_accepted() {
    let text = "from __future__ import nested_scopes, generators, division, absolute_import\n\
                from __future__ import with_statement, print_function, unicode_literals\n\
                from __future__ import barry_as_FLUFL, generator_stop, annotations as a\n";
    assert!(parses(text));
}

#[test]
fn only_the_future_imports_that_open_the_module_are_checked() {
    for text in [
        "x = 1\nfrom __future__ import nope\n",
        "'doc'\n'more'\nfrom __future__ import nope\n",
        "f'doc'\nfrom __future__ import nope\n",
        "b'doc'\nfrom __future__ import nope\n",
        "from __future__ import annotations\n'doc'\nfrom __future__ import nope\n",
        "from . import x\nfrom __future__ import nope\n",
        "from .__future__ import nope\n",
        "import __future__\nfrom __future__ import nope\n",
        "if x:\n    from __future__ import nope\n",
    ] {
        assert!(parses(text), "{text:?}");
    }
}

#[test]
fn an_unknown_feature_is_named_in_at_most_100_bytes_of_whole_characters() {
    for (name, shown) in [
        ("a".repeat(120), "a".repeat(100)),
        ("a".repeat(99) + "\u{e9}", "a".repeat(99)),
        ("a".repeat(98) + "\u{e9}", "a".repeat(98) + "\u{e9}"),
    ] {
        let text = format!("from __future__ import {name}\n");
        let source = Source::new(&text).expect("a source");
        let error = parse_module(&source, ParseOptions::default()).expect_err("an unknown feature");
        assert_eq!(
            error.message(),
            format!("future feature {shown} is not defined")
        );
    }
}
