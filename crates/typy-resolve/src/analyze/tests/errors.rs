//! The errors of `global` and `nonlocal` the second pass raises, at the declaration CPython
//! places each at: the 13 sources of the research's catalogue whose error is the second
//! pass's, and sources where the order of names and blocks decides which error is first.

use super::{analysis_error, differences};

/// Each source with the error CPython raises for it: its message, and its place, line,
/// offset, end line and end offset, offsets in bytes.
const CASES: [(&str, &str, &str, [i64; 4]); 20] = [
    (
        "nonlocal-and-global",
        "def f():\n    global x\n    nonlocal x\n",
        "name 'x' is nonlocal and global",
        [2, 5, 2, 13],
    ),
    (
        "nonlocal-and-global-reversed",
        "def f():\n    x = 1\n    def g():\n        nonlocal x\n        global x\n",
        "name 'x' is nonlocal and global",
        [4, 9, 4, 19],
    ),
    (
        "nonlocal-module",
        "nonlocal x\n",
        "nonlocal declaration not allowed at module level",
        [1, 1, 1, 11],
    ),
    (
        "nonlocal-module-second",
        "nonlocal x, y\n",
        "nonlocal declaration not allowed at module level",
        [1, 1, 1, 14],
    ),
    (
        "nonlocal-no-binding",
        "def f():\n    nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [2, 5, 2, 15],
    ),
    (
        "nonlocal-class-no-binding",
        "class C:\n    nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [2, 5, 2, 15],
    ),
    (
        "nonlocal-binding-in-class-only",
        "class C:\n    x = 1\n    def f(self):\n        nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [4, 9, 4, 19],
    ),
    (
        "nonlocal-global-binding",
        "x = 1\ndef f():\n    nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [3, 5, 3, 15],
    ),
    (
        "nonlocal-type-param",
        "def f[T]():\n    nonlocal T\n",
        "nonlocal binding not allowed for type parameter 'T'",
        [2, 5, 2, 15],
    ),
    (
        "nonlocal-type-param-class",
        "class C[T]:\n    def f(self):\n        nonlocal T\n",
        "nonlocal binding not allowed for type parameter 'T'",
        [3, 9, 3, 19],
    ),
    (
        "nonlocal-mangled",
        "class C:\n    def f(self):\n        nonlocal __x\n",
        "no binding for nonlocal '_C__x' found",
        [3, 9, 3, 21],
    ),
    (
        "nonlocal-twice-directive",
        "def f():\n    def g():\n        nonlocal x\n        nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [3, 9, 3, 19],
    ),
    (
        "nonlocal-type-param-in-class-body",
        "class C[T]:\n    nonlocal T\n",
        "nonlocal binding not allowed for type parameter 'T'",
        [2, 5, 2, 15],
    ),
    (
        "first-seen-name-wins",
        "def f():\n    import a\n    nonlocal b\n    nonlocal a\n",
        "no binding for nonlocal 'a' found",
        [4, 5, 4, 15],
    ),
    (
        "parent-error-before-child",
        "def f():\n    def g():\n        nonlocal x\n    nonlocal y\n",
        "no binding for nonlocal 'y' found",
        [4, 5, 4, 15],
    ),
    (
        "first-sibling-error-wins",
        "def f():\n    def g():\n        nonlocal y\n    def h():\n        nonlocal x\n",
        "no binding for nonlocal 'y' found",
        [3, 9, 3, 19],
    ),
    (
        "nonlocal-of-walrus-target-unbound",
        "def f():\n    def g():\n        nonlocal x\n        [(x := 1) for a in b]\n",
        "no binding for nonlocal 'x' found",
        [3, 9, 3, 19],
    ),
    (
        "nonlocal-in-comprehension-function",
        "def f():\n    [lambda: x for x in y]\n    def g():\n        nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [4, 9, 4, 19],
    ),
    (
        "nonlocal-global-declared-around",
        "def f():\n    global x\n    def g():\n        nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [4, 9, 4, 19],
    ),
    (
        "nonlocal-class-local-around",
        "def f():\n    class C:\n        x = 1\n        def g(self):\n            nonlocal x\n",
        "no binding for nonlocal 'x' found",
        [5, 13, 5, 23],
    ),
];

#[test]
fn each_source_is_refused_as_cpython_s_analysis_refuses_it() {
    let found = differences(CASES.iter().map(|&(name, source, message, place)| {
        (name, (message.to_owned(), place), analysis_error(source))
    }));
    assert!(
        found.is_empty(),
        "{} of {} differ:\n{}",
        found.len(),
        CASES.len(),
        found.join("\n")
    );
}
