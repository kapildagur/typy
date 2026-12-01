use typy_lexer::{Source, Span};
use typy_parser::{ParseOptions, parse_module};

use super::FutureFeatures;

fn features(text: &str) -> FutureFeatures {
    let source = Source::new(text).expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    FutureFeatures::of(parsed.module())
}

#[test]
fn the_future_imports_that_open_a_module_give_its_features_and_the_last_place() {
    assert_eq!(features(""), FutureFeatures::default());
    assert_eq!(features("x = 1\n"), FutureFeatures::default());
    let text =
        "'doc'\nfrom __future__ import generator_stop\nfrom __future__ import annotations\nx = 1\n";
    assert_eq!(
        features(text),
        FutureFeatures {
            annotations: true,
            location: Some(Span::new(44, 78)),
        }
    );
    assert_eq!(
        features("from __future__ import division\n"),
        FutureFeatures {
            annotations: false,
            location: Some(Span::new(0, 31)),
        }
    );
}

#[test]
fn only_a_str_docstring_and_level_zero_future_imports_open_a_module() {
    for text in [
        "x = 1\nfrom __future__ import annotations\n",
        "f'doc'\nfrom __future__ import annotations\n",
        "'doc'\n'more'\nfrom __future__ import annotations\n",
        "from . import annotations\n",
        "from os import annotations\n",
    ] {
        assert_eq!(features(text), FutureFeatures::default(), "{text:?}");
    }
}
