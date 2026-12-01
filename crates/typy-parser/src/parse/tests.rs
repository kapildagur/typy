use typy_lexer::{Severity, Source, tokenize};

use super::type_ignores::type_ignores;
use super::{ParseOptions, last_line_start, parse_module};

#[test]
fn a_parsed_module_keeps_the_warnings_of_its_source() {
    let source = Source::new("x = '\\d'\n").expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let warnings: Vec<(Severity, String)> = parsed
        .warnings()
        .iter()
        .map(|warning| (warning.severity(), warning.message()))
        .collect();
    assert_eq!(
        warnings,
        [(
            Severity::Warning,
            "\"\\d\" is an invalid escape sequence. Such sequences will not work in the future. \
             Did you mean \"\\\\d\"? A raw string is also an option."
                .to_owned()
        )]
    );
}

#[test]
fn a_parsed_module_gives_up_its_module_without_the_warnings() {
    let source = Source::new("x = '\\d'\n").expect("a source");
    let parsed = parse_module(&source, ParseOptions::default()).expect("valid Python");
    let module = parsed.module().clone();
    assert_eq!(parsed.into_module(), module);
}

#[test]
fn a_type_ignore_is_on_the_line_cpython_counts_after_any_line_ending() {
    for (text, expected) in [
        ("x = 1\ry = 2  # type: ignore\r", vec![(2, "")]),
        ("x = 1\r\ny = 2  # type: ignore\r\n", vec![(2, "")]),
        (
            "x = 1\r\ry = 2  # type: ignore[tag]\rz = 3  # type: ignore\r",
            vec![(3, "[tag]"), (4, "")],
        ),
    ] {
        let source = Source::new(text).expect("a source");
        let ignores: Vec<(i32, String)> = type_ignores(text, tokenize(&source).tokens())
            .into_iter()
            .map(|ignore| (ignore.lineno, ignore.tag))
            .collect();
        let expected: Vec<(i32, String)> = expected
            .into_iter()
            .map(|(line, tag)| (line, tag.to_owned()))
            .collect();
        assert_eq!(ignores, expected, "{text:?}");
    }
}

#[test]
fn the_tag_of_a_type_ignore_that_begins_its_line_ends_with_a_newline() {
    for (text, expected) in [
        ("x = 1  # type: ignore[a]  \n", vec![(1, "[a]  ")]),
        ("x = 1\n# type: ignore[a]\n", vec![(2, "[a]\n")]),
        ("x = 1\n# type: ignore[a]", vec![(2, "[a]\n")]),
        ("x = 1\n\t# type: ignore[a]  \r", vec![(2, "[a]  \n")]),
        ("x = 1\n\n  # type: ignore\r\ny = 2\n", vec![(3, "\n")]),
        ("x = (1,\n# type: ignore[a]\n2)\n", vec![(2, "[a]\n")]),
        ("x = (1,  # type: ignore[a]\n2)\n", vec![(1, "[a]")]),
        ("x = (\n  \\\n# type: ignore[a]\n1)\n", vec![(3, "[a]\n")]),
        ("\\\n# type: ignore[a]\nx = 1\n", vec![(2, "[a]\n")]),
        ("x = 1 + \\\n  2  # type: ignore[a]\n", vec![(2, "[a]")]),
    ] {
        let source = Source::new(text).expect("a source");
        let ignores: Vec<(i32, String)> = type_ignores(text, tokenize(&source).tokens())
            .into_iter()
            .map(|ignore| (ignore.lineno, ignore.tag))
            .collect();
        let expected: Vec<(i32, String)> = expected
            .into_iter()
            .map(|(line, tag)| (line, tag.to_owned()))
            .collect();
        assert_eq!(ignores, expected, "{text:?}");
    }
}

#[test]
fn the_last_line_is_the_one_the_final_newline_ends() {
    for (text, start) in [
        ("@d", 0),
        ("@d\n", 0),
        ("@d\r\n", 0),
        ("@d\r", 0),
        ("x\n@d\n", 2),
        ("x\r\n@d\r\n", 3),
        ("x\r@d\r", 2),
        ("x\n\n", 2),
        ("x\n   ", 2),
    ] {
        assert_eq!(last_line_start(text), start, "{text:?}");
    }
}
