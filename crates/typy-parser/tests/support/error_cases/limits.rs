//! Lexical errors against syntax errors, type comments and nesting depth.

#![allow(
    clippy::too_many_lines,
    reason = "each group is a table of cases, one after another"
)]

use super::{Case, ERROR, INDENTATION, MEMORY, TAB, TOO_DEEP, UNICODE, case, typed};

pub(super) fn lexical_and_syntax_errors() -> Vec<Case> {
    vec![
        case(
            "foo(1 2,\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 5, 1, 8],
        ),
        case("x = 1 +\n(\n", ERROR, "invalid syntax", [1, 8, 1, 9]),
        case("x = (\n1 2\n", ERROR, "'(' was never closed", [1, 5, 1, 0]),
        case("x = = 1\ny = $\n", ERROR, "invalid syntax", [1, 5, 1, 6]),
        case("$ = 1\nx = = 1\n", ERROR, "invalid syntax", [1, 1, 1, 2]),
        case(
            "x = (1, 2\ny = 3\n",
            ERROR,
            "'(' was never closed",
            [1, 5, 1, 0],
        ),
        case(
            "x = 0o8 + = 1\n",
            ERROR,
            "invalid digit '8' in octal literal",
            [1, 7, 1, 7],
        ),
        case(
            "f'{1 2}' $\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 4, 1, 7],
        ),
        case(
            "x = 'a\nb = = 1\n",
            ERROR,
            "unterminated string literal (detected at line 1)",
            [1, 5, 1, 5],
        ),
        case(
            "if x:\n    pass\n  y = 1\n",
            INDENTATION,
            "unindent does not match any outer indentation level",
            [3, 8, 3, -1],
        ),
        case(
            "if x:\n\tpass\n        pass\n",
            TAB,
            "inconsistent use of tabs and spaces in indentation",
            [3, 1, 3, 0],
        ),
        case(
            "class C:\n    @d\n",
            INDENTATION,
            "unexpected unindent",
            [2, 7, 2, -1],
        ),
        // A lexical error after the parser's error replaces it, except inside an f-string.
        case(
            "x = = 1\ny = 'abc\n",
            ERROR,
            "unterminated string literal (detected at line 2)",
            [2, 5, 2, 5],
        ),
        case(
            "f'{a b} {c'\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 4, 1, 7],
        ),
        case(
            "f'{a b}' + 'c\n",
            ERROR,
            "unterminated string literal (detected at line 1)",
            [1, 12, 1, 12],
        ),
        // An error in a literal's value is the parser's, raised where it builds the value.
        case(
            "x = '\\N{nope}'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-7: unknown \
             Unicode character name",
            [1, 5, 1, 15],
        ),
        case(
            "x = b'\u{e9}'\n",
            ERROR,
            "bytes can only contain ASCII literal characters",
            [1, 5, 1, 9],
        ),
        case(
            "f'\\N{nope}'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-7: unknown \
             Unicode character name",
            [1, 3, 1, 11],
        ),
        case(
            "t'\\N{nope}'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-7: unknown \
             Unicode character name",
            [1, 3, 1, 11],
        ),
        case(
            "f'{a b}\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 4, 1, 7],
        ),
        case(
            "x = = 1\ny = f'abc\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            "x = = 1\ny = t'abc\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            "x = = 1\ny = f'''abc\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            "if x:\n    @dec\ny\n",
            INDENTATION,
            "unexpected unindent",
            [3, 0, 3, -1],
        ),
        case(
            "if x:\n    pass\n    @d\nz = 1\n",
            INDENTATION,
            "unexpected unindent",
            [4, 0, 4, -1],
        ),
        case(
            format!("x = {}\n", "1".repeat(4301)),
            ERROR,
            "Exceeds the limit (4300 digits) for integer string conversion: value has 4301 digits; use sys.set_int_max_str_digits() to increase the limit - Consider hexadecimal for huge integer literals to avoid decimal conversion limits.",
            [1, 0, 1, 0],
        ),
        case(
            format!("x = 1\ny = (\n{})\n", "1".repeat(4301)),
            ERROR,
            "Exceeds the limit (4300 digits) for integer string conversion: value has 4301 digits; use sys.set_int_max_str_digits() to increase the limit - Consider hexadecimal for huge integer literals to avoid decimal conversion limits.",
            [3, 0, 3, 0],
        ),
        case(
            "f'{x:\\N{nope}}'\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-7: unknown Unicode character name",
            [0, 0, 0, 0],
        ),
        case(
            "t'{x:\\N{nope}}'\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-7: unknown Unicode character name",
            [0, 0, 0, 0],
        ),
        case(
            "x = f'{x:\\x1}'\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [0, 0, 0, 0],
        ),
    ]
}

pub(super) fn type_comments() -> Vec<Case> {
    vec![
        typed(
            "def f(*,  # type: int\n      a): pass\n",
            ERROR,
            "bare * has associated type comment",
            [1, 19, 1, 22],
        ),
        typed(
            "def f():  # type: () -> None\n    # type: () -> int\n    pass\n",
            ERROR,
            "Cannot have two type comments on def",
            [3, 4, 3, -1],
        ),
        typed(
            "x = [1,  # type: int\n     2]\n",
            ERROR,
            "invalid syntax",
            [1, 18, 1, 21],
        ),
        typed(
            "x = 1\n# type: int\n",
            ERROR,
            "invalid syntax",
            [2, 9, 2, 12],
        ),
        typed(
            "def f():  # type: () -> None\npass\n",
            INDENTATION,
            "expected an indented block",
            [2, 1, 2, 5],
        ),
    ]
}

pub(super) fn nesting() -> Vec<Case> {
    vec![
        case(
            format!("{}1\n", "-".repeat(5968)),
            MEMORY,
            TOO_DEEP,
            [0, 0, 0, 0],
        ),
        case(
            format!("{}x\n", "not ".repeat(5969)),
            MEMORY,
            TOO_DEEP,
            [0, 0, 0, 0],
        ),
        case(
            format!("{}0\n", "lambda: ".repeat(2984)),
            MEMORY,
            TOO_DEEP,
            [0, 0, 0, 0],
        ),
        case(
            format!("{}c\n", "a if b else ".repeat(2985)),
            MEMORY,
            TOO_DEEP,
            [0, 0, 0, 0],
        ),
        case(
            format!("{}b\n", "a ** ".repeat(2985)),
            MEMORY,
            TOO_DEEP,
            [0, 0, 0, 0],
        ),
        case(
            format!("{}1{}\n", "(".repeat(201), ")".repeat(201)),
            ERROR,
            "too many nested parentheses",
            [1, 201, 1, 201],
        ),
    ]
}
