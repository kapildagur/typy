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
    /// Where CPython reports it: the line, the column, the end line and the end column,
    /// lines and columns counted from 1 as `SyntaxError` counts them. An end column of 0
    /// or -1, or one not after the column, is CPython's way of giving no end.
    pub(crate) place: [i32; 4],
}

fn case(
    source: impl Into<String>,
    class: &'static str,
    message: &'static str,
    place: [i32; 4],
) -> Case {
    Case {
        source: source.into(),
        class,
        message,
        place,
    }
}

const ERROR: &str = "SyntaxError";
const WARNING: &str = "SyntaxWarning";
const INDENTATION: &str = "IndentationError";
const INVALID_ESCAPE_Q: &str = "\"\\q\" is an invalid escape sequence. Such sequences will not work in the future. Did you mean \"\\\\q\"? A raw string is also an option.";
const INVALID_ESCAPE_BEFORE_OPENING_BRACE: &str = "\"\\{\" is an invalid escape sequence. Such sequences will not work in the future. Did you mean \"\\\\{\"? A raw string is also an option.";

/// Returns every case, grouped by the section of the Language Reference.
#[must_use]
pub(crate) fn cases() -> Vec<Case> {
    [
        line_structure(),
        names_and_characters(),
        numeric_literals(),
        literal_values(),
        escapes(),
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
            [1, 4, 1, 0],
        ),
        case(
            "x = \\",
            ERROR,
            "unexpected EOF while parsing",
            [1, 6, 1, -1],
        ),
        case(
            "a = 1\nx \\ y\n",
            ERROR,
            "unexpected character after line continuation character",
            [2, 4, 2, 0],
        ),
        case(
            "\u{e9} \\ y\n",
            ERROR,
            "unexpected character after line continuation character",
            [1, 4, 1, 0],
        ),
        case(
            "x = \\\r\n",
            ERROR,
            "unexpected EOF while parsing",
            [1, 6, 1, -1],
        ),
        case(
            "if a:\n        b\n\tc\n",
            "TabError",
            "inconsistent use of tabs and spaces in indentation",
            [3, 1, 3, 0],
        ),
        case(
            "if a:\n    b\n  c",
            INDENTATION,
            "unindent does not match any outer indentation level",
            [3, 4, 3, -1],
        ),
        case(
            "if a:\n    b\n  c  # note\n",
            INDENTATION,
            "unindent does not match any outer indentation level",
            [3, 12, 3, -1],
        ),
        case(
            "if a:\n\tb\n        c\n",
            "TabError",
            "inconsistent use of tabs and spaces in indentation",
            [3, 1, 3, 0],
        ),
        case(
            "if a:\n    b\n  c\n",
            INDENTATION,
            "unindent does not match any outer indentation level",
            [3, 4, 3, -1],
        ),
        case(
            deep_blocks + &" ".repeat(100) + "pass\n",
            INDENTATION,
            "too many levels of indentation",
            [101, 1, 101, 0],
        ),
        case("(\n", ERROR, "'(' was never closed", [1, 1, 1, 0]),
        case(
            "x = [1,\n  (2,\n",
            ERROR,
            "'(' was never closed",
            [2, 3, 2, 0],
        ),
        case(")\n", ERROR, "unmatched ')'", [1, 1, 1, 1]),
        case(
            "(]\n",
            ERROR,
            "closing parenthesis ']' does not match opening parenthesis '('",
            [1, 2, 1, 2],
        ),
        case(
            "(\n]\n",
            ERROR,
            "closing parenthesis ']' does not match opening parenthesis '(' on line 1",
            [2, 1, 2, 1],
        ),
        case(
            "(".repeat(201),
            ERROR,
            "too many nested parentheses",
            [1, 201, 1, 201],
        ),
    ]
}

/// Names and characters (LR 2.3).
fn names_and_characters() -> Vec<Case> {
    vec![
        case("$\n", ERROR, "invalid syntax", [1, 1, 1, 2]),
        case("a ? b\n", ERROR, "invalid syntax", [1, 3, 1, 4]),
        case(
            "a€b\n",
            ERROR,
            "invalid character '€' (U+20AC)",
            [1, 2, 1, 2],
        ),
        case(
            "a\u{a0}b\n",
            ERROR,
            "invalid non-printable character U+00A0",
            [1, 2, 1, 2],
        ),
        case(
            "a\u{1}\n",
            ERROR,
            "invalid non-printable character U+0001",
            [1, 2, 1, 2],
        ),
    ]
}

/// Numeric literals (LR 2.6).
fn numeric_literals() -> Vec<Case> {
    vec![
        case(
            "012\n",
            ERROR,
            "leading zeros in decimal integer literals are not permitted; use an 0o prefix for octal integers",
            [1, 1, 1, 2],
        ),
        case(
            "0_7\n",
            ERROR,
            "leading zeros in decimal integer literals are not permitted; use an 0o prefix for octal integers",
            [1, 1, 1, 3],
        ),
        case("1abc\n", ERROR, "invalid decimal literal", [1, 1, 1, 1]),
        case("1andé\n", ERROR, "invalid decimal literal", [1, 1, 1, 1]),
        case("1__0\n", ERROR, "invalid decimal literal", [1, 2, 1, 2]),
        case("1_\n", ERROR, "invalid decimal literal", [1, 2, 1, 2]),
        case("1e+\n", ERROR, "invalid decimal literal", [1, 3, 1, 3]),
        case("1.0_\n", ERROR, "invalid decimal literal", [1, 4, 1, 4]),
        case("1.__x\n", ERROR, "invalid decimal literal", [1, 2, 1, 2]),
        case("0x\n", ERROR, "invalid hexadecimal literal", [1, 2, 1, 2]),
        case("0x1_\n", ERROR, "invalid hexadecimal literal", [1, 4, 1, 4]),
        case("0o\n", ERROR, "invalid octal literal", [1, 2, 1, 2]),
        case(
            "0o8\n",
            ERROR,
            "invalid digit '8' in octal literal",
            [1, 3, 1, 3],
        ),
        case("0b\n", ERROR, "invalid binary literal", [1, 2, 1, 2]),
        case(
            "0b12\n",
            ERROR,
            "invalid digit '2' in binary literal",
            [1, 4, 1, 4],
        ),
        case("1jx\n", ERROR, "invalid imaginary literal", [1, 2, 1, 2]),
        case("1ex\n", ERROR, "invalid decimal literal", [1, 1, 1, 1]),
        case(
            "\u{e9} = 0x\n",
            ERROR,
            "invalid hexadecimal literal",
            [1, 6, 1, 6],
        ),
        case("0b_\n", ERROR, "invalid binary literal", [1, 3, 1, 3]),
        case(
            "0b_2\n",
            ERROR,
            "invalid digit '2' in binary literal",
            [1, 4, 1, 4],
        ),
        case(
            "x = 0b\\\n1\n",
            ERROR,
            "invalid binary literal",
            [1, 6, 1, 6],
        ),
        case(
            "x = 1.5jif y else 2\n",
            WARNING,
            "invalid imaginary literal",
            [1, 8, 1, 8],
        ),
        case(
            "x = 1if x else 2\n",
            WARNING,
            "invalid decimal literal",
            [1, 5, 1, 5],
        ),
        case(
            "x = 0b1if x else 2\n",
            WARNING,
            "invalid binary literal",
            [1, 7, 1, 7],
        ),
        case(
            "x = 0x1for y\n",
            WARNING,
            "invalid hexadecimal literal",
            [1, 8, 1, 8],
        ),
    ]
}

/// The values of literals, which CPython checks after its tokenizer's errors (DIA-14).
fn literal_values() -> Vec<Case> {
    let long = "1".repeat(4301);
    vec![
        case(
            format!("x = {long}\n"),
            ERROR,
            "Exceeds the limit (4300 digits) for integer string conversion: value has 4301 digits; use sys.set_int_max_str_digits() to increase the limit - Consider hexadecimal for huge integer literals to avoid decimal conversion limits.",
            [1, 0, 1, 0],
        ),
        case(
            format!("x = {long}\ny = 0x\n"),
            ERROR,
            "invalid hexadecimal literal",
            [2, 6, 2, 6],
        ),
    ]
}

/// Escapes of strings, which CPython decodes after its tokenizer's errors (DIA-14). A
/// warning is placed at its escape, so only its line is CPython's (DIA-13).
fn escapes() -> Vec<Case> {
    vec![
        case(
            "x = '\\x4'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 5, 1, 10],
        ),
        case(
            "x = '\u{e9}\\x4'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 10-12: truncated \\xXX escape",
            [1, 5, 1, 11],
        ),
        case(
            "x = '\\u12'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-3: truncated \\uXXXX escape",
            [1, 5, 1, 11],
        ),
        case(
            "x = '\\U00110000'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-9: illegal Unicode character",
            [1, 5, 1, 17],
        ),
        case(
            "x = '\\N{NOT A NAME}'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-13: unknown Unicode character name",
            [1, 5, 1, 21],
        ),
        case(
            "x = '\\N{BOM'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-5: malformed \\N character escape",
            [1, 5, 1, 13],
        ),
        case(
            "x = b'ab\\x4'\n",
            ERROR,
            "(value error) invalid \\x escape at position 2",
            [1, 5, 1, 13],
        ),
        case(
            "x = b'\u{e9}'\n",
            ERROR,
            "bytes can only contain ASCII literal characters",
            [1, 5, 1, 9],
        ),
        case(
            "x = f'\\x4{1}'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 7, 1, 10],
        ),
        case(
            "x = '\\x4'\ny = 0x\n",
            ERROR,
            "invalid hexadecimal literal",
            [2, 6, 2, 6],
        ),
        case("x = '\\q'\n", WARNING, INVALID_ESCAPE_Q, [1, 6, 1, 8]),
        case(
            "x = '\\777'\n",
            WARNING,
            "\"\\777\" is an invalid octal escape sequence. Such sequences will not work in the future. Did you mean \"\\\\777\"? A raw string is also an option.",
            [1, 6, 1, 8],
        ),
        case(
            "x = b'\\u1234'\n",
            WARNING,
            "\"\\u\" is an invalid escape sequence. Such sequences will not work in the future. Did you mean \"\\\\u\"? A raw string is also an option.",
            [1, 5, 1, 7],
        ),
        case(
            "x = '\u{e9}\\q'\n",
            WARNING,
            INVALID_ESCAPE_Q,
            [1, 11, 1, 11],
        ),
        case(
            "x = '''ab\ncd\\qe'''\n",
            WARNING,
            INVALID_ESCAPE_Q,
            [2, 3, 2, 5],
        ),
        case(
            "x = f'{1:\\q}'\n",
            WARNING,
            INVALID_ESCAPE_Q,
            [1, 10, 1, 12],
        ),
        case("x = f'\\q{1}'\n", WARNING, INVALID_ESCAPE_Q, [1, 13, 1, 14]),
        case("x = t'\\q{1}'\n", WARNING, INVALID_ESCAPE_Q, [1, 13, 1, 14]),
    ]
}

/// String literals (LR 2.5).
fn string_literals() -> Vec<Case> {
    vec![
        case(
            "ub''\n",
            ERROR,
            "'u' and 'b' prefixes are incompatible",
            [1, 1, 1, 3],
        ),
        case(
            "bf''\n",
            ERROR,
            "'b' and 'f' prefixes are incompatible",
            [1, 1, 1, 3],
        ),
        case(
            "ft''\n",
            ERROR,
            "'f' and 't' prefixes are incompatible",
            [1, 1, 1, 3],
        ),
        case(
            "\"abc\n",
            ERROR,
            "unterminated string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "x = 'a\\\nb\n",
            ERROR,
            "unterminated string literal (detected at line 2)",
            [1, 5, 1, 5],
        ),
        case(
            "\"ab\\\"\n",
            ERROR,
            "unterminated string literal (detected at line 1); perhaps you escaped the end quote?",
            [1, 1, 1, 1],
        ),
        case(
            "\"\"\"abc",
            ERROR,
            "unterminated triple-quoted string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "x = '''abc\n\ndef\n",
            ERROR,
            "unterminated triple-quoted string literal (detected at line 3)",
            [1, 5, 1, 5],
        ),
    ]
}

/// f-strings and t-strings (LR 2.5.7, 2.5.8).
fn interpolated_strings() -> Vec<Case> {
    vec![
        case(
            "f\"abc\n",
            ERROR,
            "unterminated f-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "t'abc\n",
            ERROR,
            "unterminated t-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "f'''abc\n",
            ERROR,
            "unterminated triple-quoted f-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "f\"}\"\n",
            ERROR,
            "f-string: single '}' is not allowed",
            [1, 3, 1, 3],
        ),
        case("f\"{\"\n", ERROR, "f-string: expecting '}'", [1, 4, 1, 4]),
        case("f\"{x\"\n", ERROR, "f-string: expecting '}'", [1, 5, 1, 5]),
        case("f\"{)}\"\n", ERROR, "f-string: unmatched ')'", [1, 4, 1, 4]),
        case(
            "f\"{x:\n}\"\n",
            ERROR,
            "f-string: newlines are not allowed in format specifiers for single quoted f-strings",
            [1, 6, 1, 6],
        ),
        case(
            "f\"{1:{1:{1:{1}}}}\"\n",
            ERROR,
            "f-string: expressions nested too deeply",
            [1, 11, 1, 11],
        ),
        case(
            "t\"{1:{1:{1:{1}}}}\"\n",
            ERROR,
            "t-string: expressions nested too deeply",
            [1, 11, 1, 11],
        ),
        case(
            "f'{1:\u{e9}{1:{1:{1}}}}'\n",
            ERROR,
            "f-string: expressions nested too deeply",
            [1, 12, 1, 12],
        ),
        case(
            "f'''{1:\n{1:{1:{1}}}}'''\n",
            ERROR,
            "f-string: expressions nested too deeply",
            [2, 6, 2, 6],
        ),
        case(
            "x = f'\\{6}'\n",
            WARNING,
            INVALID_ESCAPE_BEFORE_OPENING_BRACE,
            [1, 8, 1, 8],
        ),
        case(
            "x = f'''\n\\{6}'''\n",
            WARNING,
            INVALID_ESCAPE_BEFORE_OPENING_BRACE,
            [2, 2, 2, 2],
        ),
        case(
            "x = f'\\}}'\n",
            WARNING,
            "\"\\}\" is an invalid escape sequence. Such sequences will not work in the future. Did you mean \"\\\\}\"? A raw string is also an option.",
            [1, 8, 1, 8],
        ),
    ]
}
