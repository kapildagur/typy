//! The errors CPython's first pass raises for names and declarations: future imports,
//! `global` and `nonlocal` after a use or a binding, duplicate parameters, reserved type
//! parameters and `__debug__`, from CPython 3.15's catalogue of errors after parsing.

use super::first_pass_error;

/// Each source with the error CPython's first pass raises for it: its message, and its
/// place as CPython gives it, line, offset, end line and end offset, offsets in bytes.
const CASES: [(&str, &str, &str, [i64; 4]); 71] = [
    (
        "future-undefined-not-leading",
        "x = 1\nfrom __future__ import nonexistent\n",
        "from __future__ imports must occur at the beginning of the file",
        [2, 1, 2, 35],
    ),
    (
        "future-late",
        "x = 1\nfrom __future__ import annotations\n",
        "from __future__ imports must occur at the beginning of the file",
        [2, 1, 2, 35],
    ),
    (
        "future-late-same-line",
        "from __future__ import annotations; x = 1; from __future__ import division\n",
        "from __future__ imports must occur at the beginning of the file",
        [1, 44, 1, 75],
    ),
    (
        "future-after-second-string",
        "from __future__ import annotations\n\"\"\"doc\"\"\"\nfrom __future__ import division\n",
        "from __future__ imports must occur at the beginning of the file",
        [3, 1, 3, 32],
    ),
    (
        "future-in-function",
        "def f():\n    from __future__ import annotations\n",
        "from __future__ imports must occur at the beginning of the file",
        [2, 5, 2, 39],
    ),
    (
        "future-in-if",
        "if x:\n    from __future__ import annotations\n",
        "from __future__ imports must occur at the beginning of the file",
        [2, 5, 2, 39],
    ),
    (
        "global-param",
        "def f(a):\n    global a\n",
        "name 'a' is parameter and global",
        [2, 5, 2, 13],
    ),
    (
        "global-after-assign",
        "def f():\n    x = 1\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-use",
        "def f():\n    print(x)\n    global x\n",
        "name 'x' is used prior to global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-annot",
        "def f():\n    x: int\n    global x\n",
        "annotated name 'x' can't be global",
        [3, 5, 3, 13],
    ),
    (
        "global-annot-after",
        "def f():\n    global x\n    x: int = 1\n",
        "annotated name 'x' can't be global",
        [3, 5, 3, 15],
    ),
    (
        "global-module-after-assign",
        "x = 1\nglobal x\n",
        "name 'x' is assigned to before global declaration",
        [2, 1, 2, 9],
    ),
    (
        "global-module-after-annot",
        "x: int\nglobal x\n",
        "annotated name 'x' can't be global",
        [2, 1, 2, 9],
    ),
    (
        "global-class-after-assign",
        "class C:\n    x = 1\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-def",
        "def f():\n    def x(): pass\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-del",
        "def f():\n    del x\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-augassign",
        "def f():\n    x += 1\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-second-name",
        "def f():\n    y = 1\n    global x, y\n",
        "name 'y' is assigned to before global declaration",
        [3, 5, 3, 16],
    ),
    (
        "nonlocal-param",
        "def f():\n    x = 1\n    def g(x):\n        nonlocal x\n",
        "name 'x' is parameter and nonlocal",
        [4, 9, 4, 19],
    ),
    (
        "nonlocal-after-assign",
        "def f():\n    x = 1\n    def g():\n        x = 2\n        nonlocal x\n",
        "name 'x' is assigned to before nonlocal declaration",
        [5, 9, 5, 19],
    ),
    (
        "nonlocal-after-use",
        "def f():\n    x = 1\n    def g():\n        print(x)\n        nonlocal x\n",
        "name 'x' is used prior to nonlocal declaration",
        [5, 9, 5, 19],
    ),
    (
        "nonlocal-after-annot",
        "def f():\n    x = 1\n    def g():\n        x: int\n        nonlocal x\n",
        "annotated name 'x' can't be nonlocal",
        [5, 9, 5, 19],
    ),
    (
        "nonlocal-annot-after",
        "def f():\n    x = 1\n    def g():\n        nonlocal x\n        x: int\n",
        "annotated name 'x' can't be nonlocal",
        [5, 9, 5, 15],
    ),
    (
        "global-mangled-use",
        "class C:\n    def f(self):\n        __x\n        global __x\n",
        "name '__x' is used prior to global declaration",
        [4, 9, 4, 19],
    ),
    (
        "duplicate-param",
        "def f(a, a):\n    pass\n",
        "duplicate parameter 'a' in function definition",
        [1, 10, 1, 11],
    ),
    (
        "duplicate-param-lambda",
        "lambda a, a: 0\n",
        "duplicate parameter 'a' in function definition",
        [1, 11, 1, 12],
    ),
    (
        "duplicate-param-star",
        "def f(a, *a):\n    pass\n",
        "duplicate parameter 'a' in function definition",
        [1, 11, 1, 12],
    ),
    (
        "duplicate-param-kwargs",
        "def f(a, **a):\n    pass\n",
        "duplicate parameter 'a' in function definition",
        [1, 12, 1, 13],
    ),
    (
        "duplicate-param-kwonly",
        "def f(*, a, a):\n    pass\n",
        "duplicate parameter 'a' in function definition",
        [1, 13, 1, 14],
    ),
    (
        "duplicate-param-posonly",
        "def f(a, /, a):\n    pass\n",
        "duplicate parameter 'a' in function definition",
        [1, 13, 1, 14],
    ),
    (
        "duplicate-param-mangled",
        "class C:\n    def f(self, __a, _C__a):\n        pass\n",
        "duplicate parameter '_C__a' in function definition",
        [2, 22, 2, 27],
    ),
    (
        "duplicate-type-param",
        "def f[T, T]():\n    pass\n",
        "duplicate type parameter 'T'",
        [1, 10, 1, 11],
    ),
    (
        "duplicate-type-param-class",
        "class C[T, *T]:\n    pass\n",
        "duplicate type parameter 'T'",
        [1, 12, 1, 14],
    ),
    (
        "duplicate-type-param-alias",
        "type A[T, **T] = int\n",
        "duplicate type parameter 'T'",
        [1, 11, 1, 14],
    ),
    (
        "reserved-type-param",
        "class C[__classdict__]:\n    pass\n",
        "reserved name '__classdict__' cannot be used for type parameter",
        [1, 9, 1, 22],
    ),
    (
        "reserved-type-param-function",
        "def f[__classdict__]():\n    pass\n",
        "reserved name '__classdict__' cannot be used for type parameter",
        [1, 7, 1, 20],
    ),
    (
        "reserved-type-param-tuple",
        "def f[*__classdict__]():\n    pass\n",
        "reserved name '__classdict__' cannot be used for type parameter",
        [1, 7, 1, 21],
    ),
    (
        "debug-assign",
        "__debug__ = 1\n",
        "cannot assign to __debug__",
        [1, 1, 1, 10],
    ),
    (
        "debug-augassign",
        "__debug__ += 1\n",
        "cannot assign to __debug__",
        [1, 1, 1, 10],
    ),
    (
        "debug-annassign",
        "__debug__: int\n",
        "cannot assign to __debug__",
        [1, 1, 1, 10],
    ),
    (
        "debug-annassign-value",
        "__debug__: int = 1\n",
        "cannot assign to __debug__",
        [1, 1, 1, 10],
    ),
    (
        "debug-del",
        "del __debug__\n",
        "cannot delete __debug__",
        [1, 5, 1, 14],
    ),
    (
        "debug-attribute-assign",
        "x.__debug__ = 1\n",
        "cannot assign to __debug__",
        [1, 1, 1, 12],
    ),
    (
        "debug-attribute-del",
        "del x.__debug__\n",
        "cannot delete __debug__",
        [1, 5, 1, 16],
    ),
    (
        "debug-attribute-augassign",
        "x.__debug__ += 1\n",
        "cannot assign to __debug__",
        [1, 1, 1, 12],
    ),
    (
        "debug-keyword",
        "f(__debug__=1)\n",
        "cannot assign to __debug__",
        [1, 3, 1, 14],
    ),
    (
        "debug-class-keyword",
        "class C(__debug__=1):\n    pass\n",
        "cannot assign to __debug__",
        [1, 9, 1, 20],
    ),
    (
        "debug-def",
        "def __debug__():\n    pass\n",
        "cannot assign to __debug__",
        [1, 1, 2, 9],
    ),
    (
        "debug-async-def",
        "async def __debug__():\n    pass\n",
        "cannot assign to __debug__",
        [1, 1, 2, 9],
    ),
    (
        "debug-class",
        "class __debug__:\n    pass\n",
        "cannot assign to __debug__",
        [1, 1, 2, 9],
    ),
    (
        "debug-param",
        "def f(__debug__):\n    pass\n",
        "cannot assign to __debug__",
        [1, 7, 1, 16],
    ),
    (
        "debug-param-lambda",
        "lambda __debug__: 0\n",
        "cannot assign to __debug__",
        [1, 8, 1, 17],
    ),
    (
        "debug-param-star",
        "def f(*__debug__):\n    pass\n",
        "cannot assign to __debug__",
        [1, 8, 1, 17],
    ),
    (
        "debug-param-kwonly",
        "def f(*, __debug__):\n    pass\n",
        "cannot assign to __debug__",
        [1, 10, 1, 19],
    ),
    (
        "debug-import",
        "import __debug__\n",
        "cannot assign to __debug__",
        [1, 8, 1, 17],
    ),
    (
        "debug-import-dotted",
        "import __debug__.x\n",
        "cannot assign to __debug__",
        [1, 8, 1, 19],
    ),
    (
        "debug-import-as",
        "import x as __debug__\n",
        "cannot assign to __debug__",
        [1, 8, 1, 22],
    ),
    (
        "debug-from-import",
        "from x import __debug__\n",
        "cannot assign to __debug__",
        [1, 15, 1, 24],
    ),
    (
        "debug-from-import-as",
        "from x import y as __debug__\n",
        "cannot assign to __debug__",
        [1, 15, 1, 29],
    ),
    (
        "debug-for",
        "for __debug__ in x:\n    pass\n",
        "cannot assign to __debug__",
        [1, 5, 1, 14],
    ),
    (
        "debug-with",
        "with x as __debug__:\n    pass\n",
        "cannot assign to __debug__",
        [1, 11, 1, 20],
    ),
    (
        "debug-walrus",
        "(__debug__ := 1)\n",
        "cannot assign to __debug__",
        [1, 2, 1, 11],
    ),
    (
        "debug-except",
        "try:\n    pass\nexcept E as __debug__:\n    pass\n",
        "cannot assign to __debug__",
        [3, 1, 4, 9],
    ),
    (
        "debug-match-capture",
        "match x:\n    case __debug__:\n        pass\n",
        "cannot assign to __debug__",
        [2, 10, 2, 19],
    ),
    (
        "debug-match-as",
        "match x:\n    case 1 as __debug__:\n        pass\n",
        "cannot assign to __debug__",
        [2, 10, 2, 24],
    ),
    (
        "debug-match-star",
        "match x:\n    case [*__debug__]:\n        pass\n",
        "cannot assign to __debug__",
        [2, 11, 2, 21],
    ),
    (
        "debug-match-rest",
        "match x:\n    case {**__debug__}:\n        pass\n",
        "cannot assign to __debug__",
        [2, 10, 2, 23],
    ),
    (
        "debug-match-keyword",
        "match x:\n    case C(__debug__=1):\n        pass\n",
        "cannot assign to __debug__",
        [2, 22, 2, 23],
    ),
    (
        "debug-type-alias",
        "type __debug__ = int\n",
        "cannot assign to __debug__",
        [1, 6, 1, 15],
    ),
    (
        "debug-type-param",
        "def f[__debug__]():\n    pass\n",
        "cannot assign to __debug__",
        [1, 7, 1, 16],
    ),
    (
        "debug-comprehension-target",
        "[0 for __debug__ in x]\n",
        "cannot assign to __debug__",
        [1, 8, 1, 17],
    ),
];

#[test]
fn each_source_is_refused_as_cpython_s_first_pass_refuses_it() {
    let mut differences = Vec::new();
    for (name, source, message, place) in CASES {
        let actual = first_pass_error(source);
        if actual != (message.to_owned(), place) {
            differences.push(format!(
                "{name}: CPython {message:?} {place:?}, resolver {actual:?}"
            ));
        }
    }
    assert!(
        differences.is_empty(),
        "{} of {} differ:\n{}",
        differences.len(),
        CASES.len(),
        differences.join("\n")
    );
}
