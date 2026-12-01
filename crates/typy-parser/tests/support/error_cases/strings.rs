//! Strings, f-strings and t-strings.

#![allow(
    clippy::too_many_lines,
    reason = "each group is a table of cases, one after another"
)]

use super::{Case, ERROR, UNICODE, case};

const CONTINUATION: &str = "unexpected character after line continuation character";

pub(super) fn f_strings_and_t_strings() -> Vec<Case> {
    vec![
        case(
            "f'{=}'\n",
            ERROR,
            "f-string: valid expression required before '='",
            [1, 4, 1, 5],
        ),
        case(
            "f'{!r}'\n",
            ERROR,
            "f-string: valid expression required before '!'",
            [1, 4, 1, 5],
        ),
        case(
            "f'{:x}'\n",
            ERROR,
            "f-string: valid expression required before ':'",
            [1, 4, 1, 5],
        ),
        case(
            "f'{}'\n",
            ERROR,
            "f-string: valid expression required before '}'",
            [1, 4, 1, 5],
        ),
        case(
            "f'{x y}'\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 4, 1, 7],
        ),
        case(
            "f'{x=y}'\n",
            ERROR,
            "f-string: expecting '!', or ':', or '}'",
            [1, 6, 1, 7],
        ),
        case(
            "f'{x!}'\n",
            ERROR,
            "f-string: missing conversion character",
            [1, 6, 1, 7],
        ),
        case(
            "f'{x!1}'\n",
            ERROR,
            "f-string: invalid conversion character",
            [1, 6, 1, 7],
        ),
        case(
            "f'{x!r y}'\n",
            ERROR,
            "f-string: expecting ':' or '}'",
            [1, 8, 1, 9],
        ),
        case(
            "f'{x!z}'\n",
            ERROR,
            "f-string: invalid conversion character 'z': expected 's', 'r', or 'a'",
            [1, 6, 1, 7],
        ),
        case(
            "f'{x! r}'\n",
            ERROR,
            "f-string: conversion type must come right after the exclamation mark",
            [1, 5, 1, 8],
        ),
        case(
            "f'{*}'\n",
            ERROR,
            "f-string: expecting a valid expression after '{'",
            [1, 4, 1, 5],
        ),
        case(
            "f'{lambda x: x}'\n",
            ERROR,
            "f-string: lambda expressions are not allowed without parentheses",
            [1, 4, 1, 13],
        ),
        case(
            "f'{x:{y}'\n",
            ERROR,
            "f-string: expecting '}', or format specs",
            [1, 9, 1, 10],
        ),
        case(
            "f'{x!rr}'\n",
            ERROR,
            "f-string: invalid conversion character 'rr': expected 's', 'r', or 'a'",
            [1, 6, 1, 8],
        ),
        case(
            "t'{=}'\n",
            ERROR,
            "t-string: valid expression required before '='",
            [1, 4, 1, 5],
        ),
        case(
            "t'{}'\n",
            ERROR,
            "t-string: valid expression required before '}'",
            [1, 4, 1, 5],
        ),
        case(
            "t'{x!}'\n",
            ERROR,
            "t-string: missing conversion character",
            [1, 6, 1, 7],
        ),
        case(
            "t'{x!z}'\n",
            ERROR,
            "t-string: invalid conversion character 'z': expected 's', 'r', or 'a'",
            [1, 6, 1, 7],
        ),
        case(
            "t'{lambda x: x}'\n",
            ERROR,
            "t-string: lambda expressions are not allowed without parentheses",
            [1, 4, 1, 13],
        ),
        case(
            "t'{x y}'\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 4, 1, 7],
        ),
        case(
            "f'{x:{y z}}'\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 7, 1, 10],
        ),
        case(
            "f'{x;}'\n",
            ERROR,
            "f-string: expecting '=', or '!', or ':', or '}'",
            [1, 5, 1, 6],
        ),
        case(
            "f'{x y z}'\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 4, 1, 7],
        ),
        case(
            "f'{x=;}'\n",
            ERROR,
            "f-string: expecting '!', or ':', or '}'",
            [1, 6, 1, 7],
        ),
        case(
            "t'{!r}'\n",
            ERROR,
            "t-string: valid expression required before '!'",
            [1, 4, 1, 5],
        ),
        case(
            "t'{:x}'\n",
            ERROR,
            "t-string: valid expression required before ':'",
            [1, 4, 1, 5],
        ),
        case(
            "t'{*}'\n",
            ERROR,
            "t-string: expecting a valid expression after '{'",
            [1, 4, 1, 5],
        ),
        case(
            "t'{x;}'\n",
            ERROR,
            "t-string: expecting '=', or '!', or ':', or '}'",
            [1, 5, 1, 6],
        ),
        case(
            "t'{x=y}'\n",
            ERROR,
            "t-string: expecting '!', or ':', or '}'",
            [1, 6, 1, 7],
        ),
        case(
            "t'{x=;}'\n",
            ERROR,
            "t-string: expecting '!', or ':', or '}'",
            [1, 6, 1, 7],
        ),
        case(
            "t'{x!1}'\n",
            ERROR,
            "t-string: invalid conversion character",
            [1, 6, 1, 7],
        ),
        case(
            "t'{x!r y}'\n",
            ERROR,
            "t-string: expecting ':' or '}'",
            [1, 8, 1, 9],
        ),
        case(
            "t'{x:{y}'\n",
            ERROR,
            "t-string: expecting '}', or format specs",
            [1, 9, 1, 10],
        ),
        case(
            "t'{x!}'\n",
            ERROR,
            "t-string: missing conversion character",
            [1, 6, 1, 7],
        ),
        case(
            "t'{x!r:}}'\n",
            ERROR,
            "t-string: single '}' is not allowed",
            [1, 9, 1, 9],
        ),
        case(
            "t'{x!r;}'\n",
            ERROR,
            "t-string: expecting ':' or '}'",
            [1, 7, 1, 8],
        ),
        case(
            "f'{x=!}'\n",
            ERROR,
            "f-string: missing conversion character",
            [1, 7, 1, 8],
        ),
        case(
            "f'{x=:{y}'\n",
            ERROR,
            "f-string: expecting '}', or format specs",
            [1, 10, 1, 11],
        ),
        case(
            "f'{x!:y}'\n",
            ERROR,
            "f-string: missing conversion character",
            [1, 6, 1, 7],
        ),
        case(
            "t'{x=!}'\n",
            ERROR,
            "t-string: missing conversion character",
            [1, 7, 1, 8],
        ),
        case(
            "t'{x=:{y}'\n",
            ERROR,
            "t-string: expecting '}', or format specs",
            [1, 10, 1, 11],
        ),
        case(
            "t'{x!:y}'\n",
            ERROR,
            "t-string: missing conversion character",
            [1, 6, 1, 7],
        ),
        case(
            "x = f'\\x1'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 7, 1, 10],
        ),
        case(
            "x = t'\\x1'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 7, 1, 10],
        ),
        case(
            "x = t'{x:{}}'\n",
            ERROR,
            "t-string: valid expression required before '}'",
            [1, 11, 1, 12],
        ),
        case(
            "x = t'{x:{y;}}'\n",
            ERROR,
            "t-string: expecting '=', or '!', or ':', or '}'",
            [1, 12, 1, 13],
        ),
        case(
            "x = t'{x:{y:>3}'\n",
            ERROR,
            "f-string: expecting '}', or format specs",
            [1, 13, 1, 15],
        ),
        case(
            "f'{x!r:{y}'\n",
            ERROR,
            "f-string: expecting '}', or format specs",
            [1, 11, 1, 12],
        ),
        case(
            "t'{x!r:{y}'\n",
            ERROR,
            "t-string: expecting '}', or format specs",
            [1, 11, 1, 12],
        ),
        // A conversion is named by its normalized name, quoted as Python's `repr` quotes it.
        case(
            "f'{x!r\u{200d}}'\n",
            ERROR,
            "f-string: invalid conversion character 'r\\u200d': expected 's', 'r', or 'a'",
            [1, 6, 1, 8],
        ),
        case(
            "f'{x!\u{3164}}'\n",
            ERROR,
            "f-string: invalid conversion character '\u{1160}': expected 's', 'r', or 'a'",
            [1, 6, 1, 7],
        ),
        // An error in the value of an f-string's or a t-string's literal text. CPython's
        // tokenizer gives the text in pieces, each a token: one ends after the first brace of
        // a `{{` or a `}}`, its token holding the second, and one after a `\N{...}` escape.
        // The error is placed at its piece and counts its bytes from the piece's start.
        case(
            "f'\\N{BULLET}\\x1'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 13, 1, 16],
        ),
        case(
            "t'\\N{BULLET}\\x1'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 13, 1, 16],
        ),
        case(
            "f'a\\N{BULLET}\\N{nope}'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-7: unknown Unicode character name",
            [1, 14, 1, 22],
        ),
        case(
            "f'\\x1{{'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 3, 1, 8],
        ),
        case(
            "f'\\x1}}a'\n",
            ERROR,
            "(unicode error) 'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [1, 3, 1, 8],
        ),
        case(
            "f'{x:\\N{BULLET}\\x1}'\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-2: truncated \\xXX escape",
            [0, 0, 0, 0],
        ),
        // A format spec CPython decodes in its second pass. It takes the `r` of the prefix
        // from the string its tokenizer is in, where the first pass stopped, so a raw
        // string's spec is decoded with its escapes unless that pass stopped in a raw string.
        case(
            "rf'{x:\\N}' 1 2\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-1: malformed \\N character escape",
            [0, 0, 0, 0],
        ),
        case(
            "rt'{x:\\N}' 1 2\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-1: malformed \\N character escape",
            [0, 0, 0, 0],
        ),
        case(
            "x = rf'{x:\\N}'\ny = = 1\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-1: malformed \\N character escape",
            [0, 0, 0, 0],
        ),
        case(
            "rf'{x:\\N}' + f'{1 2}'\n",
            UNICODE,
            "'unicodeescape' codec can't decode bytes in position 0-1: malformed \\N character escape",
            [0, 0, 0, 0],
        ),
        case(
            "rf'{x:\\N}' rf'{y 1}'\n",
            ERROR,
            "invalid syntax. Perhaps you forgot a comma?",
            [1, 16, 1, 19],
        ),
        // A backslash in a replacement field is a line continuation, followed here by a
        // character other than a newline.
        case("f'{x!\\nr}'\n", ERROR, CONTINUATION, [1, 7, 1, 0]),
        case("t'{x!\\nr}'\n", ERROR, CONTINUATION, [1, 7, 1, 0]),
        case("f'{x!r\\n}'\n", ERROR, CONTINUATION, [1, 8, 1, 0]),
        case("f'{x\\n}'\n", ERROR, CONTINUATION, [1, 6, 1, 0]),
        case("f'{\\n}'\n", ERROR, CONTINUATION, [1, 5, 1, 0]),
        case("f'{x \\ y}'\n", ERROR, CONTINUATION, [1, 7, 1, 0]),
        // A format spec that reaches its `}` with no text has an empty middle token, which
        // the rule for a lambda without parentheses looks for.
        case(
            "f'{lambda x:}'\n",
            ERROR,
            "f-string: lambda expressions are not allowed without parentheses",
            [1, 4, 1, 13],
        ),
        case(
            "t'{lambda x:}'\n",
            ERROR,
            "t-string: lambda expressions are not allowed without parentheses",
            [1, 4, 1, 13],
        ),
        case(
            "f'{lambda:}'\n",
            ERROR,
            "f-string: lambda expressions are not allowed without parentheses",
            [1, 4, 1, 11],
        ),
        case(
            "f'{x:{lambda y:}}'\n",
            ERROR,
            "f-string: lambda expressions are not allowed without parentheses",
            [1, 7, 1, 16],
        ),
        case(
            "f'{lambda x:{y}}'\n",
            ERROR,
            "f-string: expecting '=', or '!', or ':', or '}'",
            [1, 16, 1, 16],
        ),
    ]
}
