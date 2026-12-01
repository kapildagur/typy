//! Strings, f-strings and t-strings.

#![allow(
    clippy::too_many_lines,
    reason = "each group is a table of cases, one after another"
)]

use super::{Case, ERROR, case};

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
    ]
}
