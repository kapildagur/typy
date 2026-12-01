//! Calls, displays and comprehensions.

#![allow(
    clippy::too_many_lines,
    reason = "each group is a table of cases, one after another"
)]

use super::{Case, ERROR, case};

pub(super) fn calls() -> Vec<Case> {
    vec![
        case(
            "f(**k, *a)\n",
            ERROR,
            "iterable argument unpacking follows keyword argument unpacking",
            [1, 6, 1, 10],
        ),
        case(
            "f(x for x in y, 1)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 3, 1, 15],
        ),
        case(
            "f(a=1 for x in y)\n",
            ERROR,
            "invalid syntax. Maybe you meant '==' or ':=' instead of '='?",
            [1, 3, 1, 5],
        ),
        case(
            "f(a, b=)\n",
            ERROR,
            "expected argument value expression",
            [1, 6, 1, 8],
        ),
        case(
            "f(a=)\n",
            ERROR,
            "expected argument value expression",
            [1, 3, 1, 5],
        ),
        case(
            "f(a, x for x in y)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 6, 1, 18],
        ),
        case(
            "f(a, b, x for x in y)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 9, 1, 21],
        ),
        case(
            "f(x=1, y)\n",
            ERROR,
            "positional argument follows keyword argument",
            [1, 9, 1, 10],
        ),
        case(
            "f(**k, y)\n",
            ERROR,
            "positional argument follows keyword argument unpacking",
            [1, 9, 1, 10],
        ),
        case("f(True=1)\n", ERROR, "cannot assign to True", [1, 3, 1, 8]),
        case("f(None=1)\n", ERROR, "cannot assign to None", [1, 3, 1, 8]),
        case(
            "f(a.b=1)\n",
            ERROR,
            "expression cannot contain assignment, perhaps you meant \"==\"?",
            [1, 3, 1, 7],
        ),
        case(
            "f(**a=1)\n",
            ERROR,
            "cannot assign to keyword argument unpacking",
            [1, 3, 1, 8],
        ),
        case(
            "f(*a = 1)\n",
            ERROR,
            "cannot assign to iterable argument unpacking",
            [1, 3, 1, 9],
        ),
        case("f(*)\n", ERROR, "Invalid star expression", [1, 4, 1, 5]),
        case(
            "f(x for x in y, *z)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 3, 1, 15],
        ),
        case(
            "f(a for a in b for c in d if e, 1)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 3, 1, 31],
        ),
        case(
            "f(a=b for b in c, d)\n",
            ERROR,
            "invalid syntax. Maybe you meant '==' or ':=' instead of '='?",
            [1, 3, 1, 5],
        ),
        case(
            "f(a, b for b in c, d)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 6, 1, 18],
        ),
        case(
            "f(a, b for b in c)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 6, 1, 18],
        ),
        case(
            "f(x for x in y if z, 1)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 3, 1, 20],
        ),
        case("f(a.b := 1)\n", ERROR, "invalid syntax", [1, 7, 1, 9]),
        case("f(a=1;)\n", ERROR, "invalid syntax", [1, 6, 1, 7]),
        // At the end of a source without a final newline, CPython's tokenizer stands after
        // the `)` it read last, not after the newline it adds.
        case(
            "f(**k, *a)",
            ERROR,
            "iterable argument unpacking follows keyword argument unpacking",
            [1, 6, 1, 10],
        ),
        case(
            "int(**{'base': 10}, *['2'])",
            ERROR,
            "iterable argument unpacking follows keyword argument unpacking",
            [1, 19, 1, 27],
        ),
        case(
            "f(a, **k, *b)\n",
            ERROR,
            "iterable argument unpacking follows keyword argument unpacking",
            [1, 9, 1, 13],
        ),
        case(
            "f(*a, **k, *b)\n",
            ERROR,
            "iterable argument unpacking follows keyword argument unpacking",
            [1, 10, 1, 14],
        ),
        case(
            "f(x := 1, **k, *b)\n",
            ERROR,
            "iterable argument unpacking follows keyword argument unpacking",
            [1, 14, 1, 18],
        ),
        case(
            "f(**k, *a=)\n",
            ERROR,
            "positional argument follows keyword argument unpacking",
            [1, 11, 1, 12],
        ),
        case(
            "f(x for x in y, a.b := 1)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 3, 1, 15],
        ),
        case("f(a=;)\n", ERROR, "invalid syntax", [1, 5, 1, 6]),
        case(
            "f(a=, b)\n",
            ERROR,
            "expected argument value expression",
            [1, 3, 1, 5],
        ),
        case("f(a, ;)\n", ERROR, "invalid syntax", [1, 6, 1, 7]),
        case(
            "f(a=1, b for b in c)\n",
            ERROR,
            "Generator expression must be parenthesized",
            [1, 8, 1, 20],
        ),
        case(
            "f(x=1, True)\n",
            ERROR,
            "positional argument follows keyword argument",
            [1, 12, 1, 13],
        ),
        case(
            "f(False=1)\n",
            ERROR,
            "cannot assign to False",
            [1, 3, 1, 9],
        ),
        case("f(**)\n", ERROR, "invalid syntax", [1, 5, 1, 6]),
        case("f(**a=)\n", ERROR, "invalid syntax", [1, 6, 1, 7]),
    ]
}

pub(super) fn comprehensions_and_displays() -> Vec<Case> {
    vec![
        case(
            "[**a for a in b]\n",
            ERROR,
            "cannot use dict unpacking in list comprehension",
            [1, 2, 1, 5],
        ),
        case(
            "(**a for a in b)\n",
            ERROR,
            "cannot use dict unpacking in generator expression",
            [1, 2, 1, 5],
        ),
        case(
            "[a, b for a, b in c]\n",
            ERROR,
            "did you forget parentheses around the comprehension target?",
            [1, 2, 1, 6],
        ),
        case(
            "[a, for a in c]\n",
            ERROR,
            "did you forget parentheses around the comprehension target?",
            [1, 2, 1, 4],
        ),
        case(
            "{a, b for a, b in c}\n",
            ERROR,
            "did you forget parentheses around the comprehension target?",
            [1, 2, 1, 6],
        ),
        case(
            "[x for x y]\n",
            ERROR,
            "'in' expected after for-loop variables",
            [1, 10, 1, 11],
        ),
        case(
            "[x for f() in y]\n",
            ERROR,
            "cannot assign to function call",
            [1, 8, 1, 11],
        ),
        case(
            "{**a if b else c}\n",
            ERROR,
            "invalid double starred expression. Did you forget to wrap the conditional expression in parentheses?",
            [1, 2, 1, 17],
        ),
        case(
            "{*a: 1}\n",
            ERROR,
            "cannot use a starred expression in a dictionary key",
            [1, 2, 1, 4],
        ),
        case(
            "{**a: 1}\n",
            ERROR,
            "cannot use dict unpacking in a dictionary key",
            [1, 2, 1, 5],
        ),
        case(
            "{1: *a}\n",
            ERROR,
            "cannot use a starred expression in a dictionary value",
            [1, 5, 1, 7],
        ),
        case(
            "{1: **a}\n",
            ERROR,
            "cannot use dict unpacking in a dictionary value",
            [1, 5, 1, 8],
        ),
        case(
            "{1: 2, 3}\n",
            ERROR,
            "':' expected after dictionary key",
            [1, 8, 1, 0],
        ),
        case(
            "{1: 2, 3: *a}\n",
            ERROR,
            "cannot use a starred expression in a dictionary value",
            [1, 11, 1, 13],
        ),
        case(
            "{1: 2, 3: **a}\n",
            ERROR,
            "cannot use dict unpacking in a dictionary value",
            [1, 11, 1, 14],
        ),
        case(
            "{1:}\n",
            ERROR,
            "expression expected after dictionary key and ':'",
            [1, 3, 1, 4],
        ),
        case(
            "{1: 2, 3:}\n",
            ERROR,
            "expression expected after dictionary key and ':'",
            [1, 9, 1, 10],
        ),
        case(
            "x = [**a for a in b]\n",
            ERROR,
            "cannot use dict unpacking in list comprehension",
            [1, 6, 1, 9],
        ),
        case(
            "x = {**a, b}\n",
            ERROR,
            "':' expected after dictionary key",
            [1, 11, 1, 0],
        ),
        case(
            "x = {a: 1, **b: 2}\n",
            ERROR,
            "invalid syntax",
            [1, 15, 1, 16],
        ),
        case(
            "x = {a: 1, b}\n",
            ERROR,
            "':' expected after dictionary key",
            [1, 12, 1, 0],
        ),
        case(
            "x = {**a if b else c: 1}\n",
            ERROR,
            "invalid double starred expression. Did you forget to wrap the conditional expression in parentheses?",
            [1, 6, 1, 21],
        ),
        case("x = {a: 1, *b}\n", ERROR, "invalid syntax", [1, 12, 1, 13]),
        case(
            "[x for (a, b()) in c]\n",
            ERROR,
            "cannot assign to function call",
            [1, 12, 1, 15],
        ),
        case(
            "x = {a: b for b in c d}\n",
            ERROR,
            "invalid syntax",
            [1, 22, 1, 23],
        ),
        case("x = {**}\n", ERROR, "invalid syntax", [1, 8, 1, 9]),
        case(
            "x = {**a for a in b c}\n",
            ERROR,
            "cannot use dict unpacking here",
            [1, 6, 1, 8],
        ),
        case(
            "[x for x in y if]\n",
            ERROR,
            "invalid syntax",
            [1, 17, 1, 18],
        ),
        case(
            "[x async for x in y if]\n",
            ERROR,
            "invalid syntax",
            [1, 23, 1, 24],
        ),
        case(
            "[x for x in y z]\n",
            ERROR,
            "invalid syntax",
            [1, 15, 1, 16],
        ),
        case(
            "{x for x in y z}\n",
            ERROR,
            "invalid syntax",
            [1, 15, 1, 16],
        ),
        case("[**]\n", ERROR, "invalid syntax", [1, 2, 1, 4]),
        case("{*}\n", ERROR, "invalid syntax", [1, 3, 1, 4]),
        case("{*a: }\n", ERROR, "invalid syntax", [1, 6, 1, 7]),
        case(
            "{**a: }\n",
            ERROR,
            "cannot use dict unpacking here",
            [1, 2, 1, 4],
        ),
        case(
            "{1:, 2: 3}\n",
            ERROR,
            "expression expected after dictionary key and ':'",
            [1, 3, 1, 4],
        ),
        case("{1: 2, 3: *}\n", ERROR, "invalid syntax", [1, 11, 1, 12]),
        case("{1: 2, 3: **}\n", ERROR, "invalid syntax", [1, 11, 1, 13]),
        case("{1: 2, 3: ;}\n", ERROR, "invalid syntax", [1, 11, 1, 12]),
        case("[x for in y]\n", ERROR, "invalid syntax", [1, 8, 1, 10]),
        case(
            "[x for a, b y]\n",
            ERROR,
            "'in' expected after for-loop variables",
            [1, 13, 1, 14],
        ),
    ]
}
