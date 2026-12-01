//! Lexical errors against syntax errors, the places of errors at the end of the input and
//! across lines, type comments and nesting depth.

#![allow(
    clippy::too_many_lines,
    reason = "each group is a table of cases, one after another"
)]

use super::{Case, ERROR, INDENTATION, MEMORY, TAB, TOO_DEEP, UNICODE, case, typed};

pub(super) fn lexical_and_syntax_errors() -> Vec<Case> {
    [
        lexical_errors_against_syntax_errors(),
        lexical_errors_the_tokenizer_does_not_raise(),
        places(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn lexical_errors_against_syntax_errors() -> Vec<Case> {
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
        // A later lexical error replaces an error in a literal's value as it replaces the
        // parser's, but not an error that is no SyntaxError.
        case(
            "x = '\\N{nope}'\ny = 'abc\n",
            ERROR,
            "unterminated string literal (detected at line 2)",
            [2, 5, 2, 5],
        ),
        case(
            "x = '\\N{nope}'\ny = (\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-7: unknown \
             Unicode character name",
            [1, 5, 1, 15],
        ),
        case(
            format!("{}1\nx = 'abc\n", "-".repeat(5968)),
            MEMORY,
            TOO_DEEP,
            [0, 0, 0, 0],
        ),
        case(
            "f'{x:\\N{nope}}'\ny = 'abc\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-7: unknown Unicode character name",
            [0, 0, 0, 0],
        ),
        // CPython reports its generic `unexpected indent` without reading on, so a lexical
        // error later in the source does not replace it.
        case(
            "  x = 1 \u{2502}\n",
            INDENTATION,
            "unexpected indent",
            [1, 2, 1, -1],
        ),
        case("  08\n", INDENTATION, "unexpected indent", [1, 2, 1, -1]),
        case(" 'abc\n", INDENTATION, "unexpected indent", [1, 1, 1, -1]),
        case(
            "\n\n   x = (\n",
            INDENTATION,
            "unexpected indent",
            [3, 3, 3, -1],
        ),
        case(
            "x y \u{2502}\n",
            ERROR,
            "invalid character '\u{2502}' (U+2502)",
            [1, 5, 1, 5],
        ),
        // An f-string or a t-string left open at the end of a source without a final
        // newline fails on the token after it.
        case(
            "f\"",
            ERROR,
            "unterminated f-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "f\"abc",
            ERROR,
            "unterminated f-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "f'{x}",
            ERROR,
            "unterminated f-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "x = f\"{y}(",
            ERROR,
            "unterminated f-string literal (detected at line 1)",
            [1, 5, 1, 5],
        ),
        case(
            "a = f\"\"\"",
            ERROR,
            "unterminated triple-quoted f-string literal (detected at line 1)",
            [1, 5, 1, 5],
        ),
        case(
            "t'",
            ERROR,
            "unterminated t-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
        case(
            "t'''",
            ERROR,
            "unterminated triple-quoted t-string literal (detected at line 1)",
            [1, 1, 1, 1],
        ),
    ]
}

/// Lexical errors CPython's tokenizer gives without raising them: of indentation, of a
/// line continuation and of the end of the input.
fn lexical_errors_the_tokenizer_does_not_raise() -> Vec<Case> {
    let deep_blocks: String = (0..100)
        .map(|depth| "    ".repeat(depth) + "if x:\n")
        .collect();
    vec![
        // After the parser's error they do not replace it.
        case(
            "x = = 1\nif x:\n    pass\n  y = 1\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            "x = = 1\nif x:\n\tpass\n        pass\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            format!("x = = 1\n{deep_blocks}{}pass\n", "    ".repeat(100)),
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            "x = = 1\ny = 1 \\ 2\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            "x = = 1\ny = 1 + \\\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        case(
            "f'{1 2}' + \\ 3\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 4, 1, 7],
        ),
        // Unless a bracket is left open there, opened on a line before the parser's
        // furthest token.
        case(
            "x = (\n= 1 \\ 2)\n",
            ERROR,
            "'(' was never closed",
            [1, 5, 1, 0],
        ),
        case("x = (= 1 \\ 2)\n", ERROR, "invalid syntax", [1, 6, 1, 7]),
        case(
            "(\nx = = 1\n\\ y\n",
            ERROR,
            "'(' was never closed",
            [1, 1, 1, 0],
        ),
        case(
            "x = [\n1 2,\n3 \\ 4]\n",
            ERROR,
            "'[' was never closed",
            [1, 5, 1, 0],
        ),
        case(
            "x = (\nf'{1 2}' \\ 3)\n",
            ERROR,
            "'(' was never closed",
            [1, 5, 1, 0],
        ),
        // The end of the input after a backslash, inside brackets, is a bracket left open.
        case("x = (1 + \\\n", ERROR, "'(' was never closed", [1, 5, 1, 0]),
        case(
            "x = (\n= 1 + \\\n",
            ERROR,
            "'(' was never closed",
            [1, 5, 1, 0],
        ),
        case(
            "x = = 1\ny = (1 + \\\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
        // The tokenizer fails as it reads a line's indentation, before the line's tokens.
        case(
            "if x:\n    pass\n  y = = 1\n",
            INDENTATION,
            "unindent does not match any outer indentation level",
            [3, 10, 3, -1],
        ),
        case(
            "x = 1\n  \\ y\n",
            ERROR,
            "unexpected character after line continuation character",
            [2, 4, 2, 0],
        ),
        case(
            "def f():\n    pass\n     \\\n",
            ERROR,
            "unexpected EOF while parsing",
            [3, 7, 3, -1],
        ),
    ]
}

/// Errors placed where CPython places them at the end of the input, across lines, and
/// after non-ASCII text.
fn places() -> Vec<Case> {
    vec![
        // CPython's ENDMARKER has no column: an error there has its line, the last read.
        case("@d\n", ERROR, "invalid syntax", [1, 0, 1, 0]),
        case("@d\n\n", ERROR, "invalid syntax", [2, 0, 2, 0]),
        case("x = 1\n@d\n", ERROR, "invalid syntax", [2, 0, 2, 0]),
        case("x = 1\r\n@d\r\n", ERROR, "invalid syntax", [2, 0, 2, 0]),
        case("@d", ERROR, "invalid syntax", [1, 0, 1, 0]),
        // CPython reads a source without a final newline with one added.
        case("x = 1 +", ERROR, "invalid syntax", [1, 8, 1, 9]),
        case("class C", ERROR, "expected ':'", [1, 8, 1, 9]),
        case("x = 1 +\n\n\n", ERROR, "invalid syntax", [1, 8, 1, 9]),
        case(
            "if x:",
            INDENTATION,
            "expected an indented block after 'if' statement on line 1",
            [1, 6, 1, -1],
        ),
        case(
            "class C:\n    def f(self):\n",
            INDENTATION,
            "expected an indented block after function definition on line 2",
            [2, 17, 2, -1],
        ),
        // A NEWLINE after a comment starts at the comment, as CPython's tokenizer skips the
        // comment as part of it, and ends after the newline, the one CPython adds included.
        case("try  # c\n", ERROR, "expected ':'", [1, 6, 1, 10]),
        case("try  # c", ERROR, "expected ':'", [1, 6, 1, 10]),
        case("try  # c\r\n", ERROR, "expected ':'", [1, 6, 1, 10]),
        case("try  # c\r", ERROR, "expected ':'", [1, 6, 1, 10]),
        case("try \\\n  # c\n", ERROR, "expected ':'", [2, 3, 2, 7]),
        case(
            "for x in y  # \u{e9}\u{e9}\n",
            ERROR,
            "expected ':'",
            [1, 13, 1, 18],
        ),
        case("x = 1 +  # c\n", ERROR, "invalid syntax", [1, 10, 1, 14]),
        case("x = 1 +  # c", ERROR, "invalid syntax", [1, 10, 1, 14]),
        case("try  # type: int\n", ERROR, "expected ':'", [1, 6, 1, 18]),
        case(
            "try  # type: ignore\n",
            ERROR,
            "expected ':'",
            [1, 6, 1, 21],
        ),
        // An error at the token after the NEWLINE is placed where the tokenizer stands,
        // after the comment.
        case(
            "if x:  # c\n",
            INDENTATION,
            "expected an indented block after 'if' statement on line 1",
            [1, 11, 1, -1],
        ),
        case(
            "if x:  # c",
            INDENTATION,
            "expected an indented block after 'if' statement on line 1",
            [1, 11, 1, -1],
        ),
        case(
            "class C:  # \u{e9}\n",
            INDENTATION,
            "expected an indented block after class definition on line 1",
            [1, 14, 1, -1],
        ),
        case(
            "import a from b",
            ERROR,
            "Did you mean to use 'from ... import ...' instead?",
            [1, 1, 1, 16],
        ),
        // A key over several lines is placed on its first line, at the column of its last
        // character on its last line.
        case(
            "{1: 2, (a +\nb)}\n",
            ERROR,
            "':' expected after dictionary key",
            [1, 1, 2, 0],
        ),
        case(
            "{1: 2, (\u{e9} +\n\u{e9}\u{e9})}\n",
            ERROR,
            "':' expected after dictionary key",
            [1, 4, 2, 0],
        ),
        case(
            "{1: 2, '''a\nbc'''}\n",
            ERROR,
            "':' expected after dictionary key",
            [1, 5, 2, 0],
        ),
        // Strings joined across lines are placed on their last line, from the column they
        // start at, which can fall inside a character there.
        case(
            "(\n  'a'\n'\u{e9}' 2)\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [3, 2, 3, 4],
        ),
        // CPython counts the end of an error over several lines on its first line, without
        // that line's newline.
        case(
            "[x\nfor x in y] = 1\n",
            ERROR,
            "cannot assign to list comprehension here. Maybe you meant '==' instead of '='?",
            [1, 1, 2, 3],
        ),
        case(
            "[\u{e9}\u{e9}\u{e9}\u{e9}\nfor x in y] = 1\n",
            ERROR,
            "cannot assign to list comprehension here. Maybe you meant '==' instead of '='?",
            [1, 1, 2, 6],
        ),
    ]
}

pub(super) fn type_comments() -> Vec<Case> {
    vec![
        // A type comment is a token of its own, and a type: ignore is skipped, so the
        // NEWLINE after either starts at the newline.
        typed("try  # type: int\n", ERROR, "expected ':'", [1, 14, 1, 17]),
        typed(
            "try  # type: ignore\n",
            ERROR,
            "expected ':'",
            [1, 20, 1, 21],
        ),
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
