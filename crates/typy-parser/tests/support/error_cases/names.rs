//! Names NFKC makes a constant, the future features a module imports, and `<>`.

use super::{Case, ERROR, VALUE, case};

pub(super) fn constant_names() -> Vec<Case> {
    let none = "identifier field can't represent 'None' constant";
    vec![
        case("\u{1d40d}one = 1\n", VALUE, none, [0, 0, 0, 0]),
        case(
            "x = \u{1d413}rue\n",
            VALUE,
            "identifier field can't represent 'True' constant",
            [0, 0, 0, 0],
        ),
        case(
            "def \u{1d405}alse(): pass\n",
            VALUE,
            "identifier field can't represent 'False' constant",
            [0, 0, 0, 0],
        ),
        case(
            "f(\u{1d413}rue=1)\n",
            VALUE,
            "identifier field can't represent 'True' constant",
            [0, 0, 0, 0],
        ),
        case("import \u{1d40d}one\n", VALUE, none, [0, 0, 0, 0]),
        case("x.\u{1d40d}one\n", VALUE, none, [0, 0, 0, 0]),
        // The error stops the parse, so no lexical error after it replaces it.
        case("\u{1d40d}one = (\n", VALUE, none, [0, 0, 0, 0]),
        case("\u{1d40d}one $\n", VALUE, none, [0, 0, 0, 0]),
        // A name no rule reads as a name raises nothing.
        case(
            "x = 1 +\n\u{1d40d}one\n",
            ERROR,
            "invalid syntax",
            [1, 8, 1, 9],
        ),
        case(
            "x = $\n\u{1d40d}one\n",
            ERROR,
            "invalid syntax",
            [1, 5, 1, 6],
        ),
    ]
}

/// Future imports CPython refuses once the module parses, placed in bytes.
pub(super) fn future_imports() -> Vec<Case> {
    let nope = "future feature nope is not defined";
    vec![
        case("from __future__ import nope\n", ERROR, nope, [1, 24, 1, 28]),
        case(
            "from __future__ import braces\n",
            ERROR,
            "not a chance",
            [1, 24, 1, 30],
        ),
        case(
            "from __future__ import *\n",
            ERROR,
            "future feature * is not defined",
            [1, 24, 1, 25],
        ),
        case(
            "from __future__ import (nope as n)\n",
            ERROR,
            nope,
            [1, 25, 1, 34],
        ),
        case(
            "from __future__ import (nope\nas n)\n",
            ERROR,
            nope,
            [1, 25, 2, 5],
        ),
        case(
            "from __future__ import nope, braces\n",
            ERROR,
            nope,
            [1, 24, 1, 28],
        ),
        case(
            "from __future__ import annotations as a, braces\n",
            ERROR,
            "not a chance",
            [1, 42, 1, 48],
        ),
        case(
            "from __future__ import barry_as_FLUFL, nope\n",
            ERROR,
            nope,
            [1, 40, 1, 44],
        ),
        case(
            "from __future__ import annotations\nfrom __future__ import nope\n",
            ERROR,
            nope,
            [2, 24, 2, 28],
        ),
        case(
            "from __future__ import annotations; from __future__ import nope\n",
            ERROR,
            nope,
            [1, 60, 1, 64],
        ),
    ]
}

/// Future imports after a docstring, placed in bytes, and in a module that does not parse.
pub(super) fn future_imports_in_context() -> Vec<Case> {
    let nope = "future feature nope is not defined";
    vec![
        // A docstring may come first: a `str`, joined or with a prefix, and comments.
        case(
            "'doc'\nfrom __future__ import annotations, nope\n",
            ERROR,
            nope,
            [2, 37, 2, 41],
        ),
        case(
            "\"\"\"doc\"\"\"\n\n# c\nfrom __future__ import nope\n",
            ERROR,
            nope,
            [4, 24, 4, 28],
        ),
        case(
            "u'doc'\nfrom __future__ import nope\n",
            ERROR,
            nope,
            [2, 24, 2, 28],
        ),
        case(
            "'a' 'b'\nfrom __future__ import nope\n",
            ERROR,
            nope,
            [2, 24, 2, 28],
        ),
        // CPython's future.c counts columns in bytes, and gives the name in NFKC.
        case(
            "'\u{e9}'; from __future__ import nope\n",
            ERROR,
            nope,
            [1, 30, 1, 34],
        ),
        case(
            "from __future__ import nop\u{e9}\n",
            ERROR,
            "future feature nop\u{e9} is not defined",
            [1, 24, 1, 29],
        ),
        case(
            "from __future__ import \u{1d41a}ope\n",
            ERROR,
            "future feature aope is not defined",
            [1, 24, 1, 31],
        ),
        // A module that does not parse has the parser's error; a warning changes nothing.
        case(
            "from __future__ import nope\nx = (\n",
            ERROR,
            "'(' was never closed",
            [2, 5, 2, 0],
        ),
        case(
            "from __future__ import nope\nx = '\\d'\n",
            ERROR,
            nope,
            [1, 24, 1, 28],
        ),
    ]
}

/// `<>`, an error with a hint, which `barry_as_FLUFL` makes the inequality operator.
pub(super) fn barry_as_flufl() -> Vec<Case> {
    vec![
        case(
            "from __future__ import annotations\nx = 1 <>\n",
            ERROR,
            "invalid syntax.  Maybe you meant '!=' instead of '<>'?",
            [2, 7, 2, 9],
        ),
        case(
            "from __future__ import barry_as_FLUFL\nx = 1 <>\n",
            ERROR,
            "invalid syntax",
            [2, 9, 2, 10],
        ),
        case(
            "from __future__ import barry_as_FLUFL\nx <> \n",
            ERROR,
            "invalid syntax",
            [2, 6, 2, 7],
        ),
        case(
            "from __future__ import barry_as_FLUFL\n1 < > 2\n",
            ERROR,
            "invalid syntax",
            [2, 5, 2, 6],
        ),
        case(
            "from __future__ import barry_as_FLUFL\nif x <> y\n",
            ERROR,
            "expected ':'",
            [2, 10, 2, 11],
        ),
        case(
            "from __future__ import barry_as_FLUFL\nf'{1 != 2}'\n",
            ERROR,
            "with Barry as BDFL, use '<>' instead of '!='",
            [2, 6, 2, 8],
        ),
    ]
}
