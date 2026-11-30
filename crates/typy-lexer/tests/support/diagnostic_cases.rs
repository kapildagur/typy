//! Sources CPython 3.15 refuses or warns about while tokenizing, with what it reports.
//!
//! `tests/diagnostics.rs` checks the lexer against this table, and the oracle tests check
//! the table against CPython, so the two cannot drift apart.

/// A source and the first diagnostic CPython reports for it.
pub(crate) struct Case {
    pub(crate) source: String,
    /// The exception or warning class, such as `TabError`.
    pub(crate) class: &'static str,
    pub(crate) message: &'static str,
    /// The line CPython reports, from 1.
    pub(crate) line: u32,
}

fn case(source: impl Into<String>, class: &'static str, message: &'static str, line: u32) -> Case {
    Case {
        source: source.into(),
        class,
        message,
        line,
    }
}

const ERROR: &str = "SyntaxError";
const WARNING: &str = "SyntaxWarning";
const INDENTATION: &str = "IndentationError";

/// Returns every case, grouped by the section of the Language Reference.
#[must_use]
pub(crate) fn cases() -> Vec<Case> {
    [
        line_structure(),
        names_and_characters(),
        numeric_literals(),
        string_literals(),
        interpolated_strings(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Line structure (LR 2.1).
fn line_structure() -> Vec<Case> {
    let deep_blocks: String = (0..100)
        .map(|level| " ".repeat(level) + "if x:\n")
        .collect();
    vec![
        case(
            "x \\ y\n",
            ERROR,
            "unexpected character after line continuation character",
            1,
        ),
        case("x = \\", ERROR, "unexpected EOF while parsing", 1),
        case(
            "if a:\n\tb\n        c\n",
            "TabError",
            "inconsistent use of tabs and spaces in indentation",
            3,
        ),
        case(
            "if a:\n    b\n  c\n",
            INDENTATION,
            "unindent does not match any outer indentation level",
            3,
        ),
        case(
            deep_blocks + &" ".repeat(100) + "pass\n",
            INDENTATION,
            "too many levels of indentation",
            101,
        ),
        case("(\n", ERROR, "'(' was never closed", 1),
        case("x = [1,\n  (2,\n", ERROR, "'(' was never closed", 2),
        case(")\n", ERROR, "unmatched ')'", 1),
        case(
            "(]\n",
            ERROR,
            "closing parenthesis ']' does not match opening parenthesis '('",
            1,
        ),
        case(
            "(\n]\n",
            ERROR,
            "closing parenthesis ']' does not match opening parenthesis '(' on line 1",
            2,
        ),
        case("(".repeat(201), ERROR, "too many nested parentheses", 1),
    ]
}

/// Names and characters (LR 2.3).
fn names_and_characters() -> Vec<Case> {
    vec![
        case("$\n", ERROR, "invalid syntax", 1),
        case("a ? b\n", ERROR, "invalid syntax", 1),
        case("a€b\n", ERROR, "invalid character '€' (U+20AC)", 1),
        case(
            "a\u{a0}b\n",
            ERROR,
            "invalid non-printable character U+00A0",
            1,
        ),
        case(
            "a\u{1}\n",
            ERROR,
            "invalid non-printable character U+0001",
            1,
        ),
    ]
}

/// Numeric literals (LR 2.4.5 to 2.4.7).
fn numeric_literals() -> Vec<Case> {
    vec![
        case(
            "012\n",
            ERROR,
            "leading zeros in decimal integer literals are not permitted; use an 0o prefix for octal integers",
            1,
        ),
        case(
            "0_7\n",
            ERROR,
            "leading zeros in decimal integer literals are not permitted; use an 0o prefix for octal integers",
            1,
        ),
        case("1abc\n", ERROR, "invalid decimal literal", 1),
        case("1andé\n", ERROR, "invalid decimal literal", 1),
        case("1__0\n", ERROR, "invalid decimal literal", 1),
        case("1_\n", ERROR, "invalid decimal literal", 1),
        case("1e+\n", ERROR, "invalid decimal literal", 1),
        case("1.0_\n", ERROR, "invalid decimal literal", 1),
        case("1.__x\n", ERROR, "invalid decimal literal", 1),
        case("0x\n", ERROR, "invalid hexadecimal literal", 1),
        case("0x1_\n", ERROR, "invalid hexadecimal literal", 1),
        case("0o\n", ERROR, "invalid octal literal", 1),
        case("0o8\n", ERROR, "invalid digit '8' in octal literal", 1),
        case("0b\n", ERROR, "invalid binary literal", 1),
        case("0b12\n", ERROR, "invalid digit '2' in binary literal", 1),
        case("1jx\n", ERROR, "invalid imaginary literal", 1),
        case("x = 1if x else 2\n", WARNING, "invalid decimal literal", 1),
        case("x = 0b1if x else 2\n", WARNING, "invalid binary literal", 1),
        case("x = 0x1for y\n", WARNING, "invalid hexadecimal literal", 1),
    ]
}

/// String literals (LR 2.4.1).
fn string_literals() -> Vec<Case> {
    vec![
        case("ub''\n", ERROR, "'u' and 'b' prefixes are incompatible", 1),
        case("bf''\n", ERROR, "'b' and 'f' prefixes are incompatible", 1),
        case("ft''\n", ERROR, "'f' and 't' prefixes are incompatible", 1),
        case(
            "\"abc\n",
            ERROR,
            "unterminated string literal (detected at line 1)",
            1,
        ),
        case(
            "x = 'a\\\nb\n",
            ERROR,
            "unterminated string literal (detected at line 2)",
            1,
        ),
        case(
            "\"ab\\\"\n",
            ERROR,
            "unterminated string literal (detected at line 1); perhaps you escaped the end quote?",
            1,
        ),
        case(
            "\"\"\"abc",
            ERROR,
            "unterminated triple-quoted string literal (detected at line 1)",
            1,
        ),
        case(
            "x = '''abc\n\ndef\n",
            ERROR,
            "unterminated triple-quoted string literal (detected at line 3)",
            1,
        ),
    ]
}

/// f-strings and t-strings (LR 2.4.3).
fn interpolated_strings() -> Vec<Case> {
    vec![
        case(
            "f\"abc\n",
            ERROR,
            "unterminated f-string literal (detected at line 1)",
            1,
        ),
        case(
            "t'abc\n",
            ERROR,
            "unterminated t-string literal (detected at line 1)",
            1,
        ),
        case(
            "f'''abc\n",
            ERROR,
            "unterminated triple-quoted f-string literal (detected at line 1)",
            1,
        ),
        case("f\"}\"\n", ERROR, "f-string: single '}' is not allowed", 1),
        case("f\"{\"\n", ERROR, "f-string: expecting '}'", 1),
        case("f\"{x\"\n", ERROR, "f-string: expecting '}'", 1),
        case("f\"{)}\"\n", ERROR, "f-string: unmatched ')'", 1),
        case(
            "f\"{x:\n}\"\n",
            ERROR,
            "f-string: newlines are not allowed in format specifiers for single quoted f-strings",
            1,
        ),
        case(
            "f\"{1:{1:{1:{1}}}}\"\n",
            ERROR,
            "f-string: expressions nested too deeply",
            1,
        ),
        case(
            "t\"{1:{1:{1:{1}}}}\"\n",
            ERROR,
            "t-string: expressions nested too deeply",
            1,
        ),
        case(
            "x = f'\\{6}'\n",
            WARNING,
            "\"\\{\" is an invalid escape sequence. Such sequences will not work in the future. Did you mean \"\\\\{\"? A raw string is also an option.",
            1,
        ),
    ]
}
