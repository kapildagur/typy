//! Errors of `global` and `nonlocal` the second pass raises, at the declaration CPython
//! places each at: the 13 sources of CPython 3.15's catalogue of errors after parsing whose
//! error is the second pass's, and sources where the order of names and blocks decides
//! which error is first.

use super::Case;

/// Each source with the error CPython's `compile()` raises for it.
pub(crate) const CASES: [Case; 20] = [
    (
        "nonlocal-and-global",
        "def f():\n    global x\n    nonlocal x\n",
        "SyntaxError",
        "name 'x' is nonlocal and global",
        Some([2, 5, 2, 13]),
    ),
    (
        "nonlocal-and-global-reversed",
        "def f():\n    x = 1\n    def g():\n        nonlocal x\n        global x\n",
        "SyntaxError",
        "name 'x' is nonlocal and global",
        Some([4, 9, 4, 19]),
    ),
    (
        "nonlocal-module",
        "nonlocal x\n",
        "SyntaxError",
        "nonlocal declaration not allowed at module level",
        Some([1, 1, 1, 11]),
    ),
    (
        "nonlocal-module-second",
        "nonlocal x, y\n",
        "SyntaxError",
        "nonlocal declaration not allowed at module level",
        Some([1, 1, 1, 14]),
    ),
    (
        "nonlocal-no-binding",
        "def f():\n    nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([2, 5, 2, 15]),
    ),
    (
        "nonlocal-class-no-binding",
        "class C:\n    nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([2, 5, 2, 15]),
    ),
    (
        "nonlocal-binding-in-class-only",
        "class C:\n    x = 1\n    def f(self):\n        nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([4, 9, 4, 19]),
    ),
    (
        "nonlocal-global-binding",
        "x = 1\ndef f():\n    nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([3, 5, 3, 15]),
    ),
    (
        "nonlocal-type-param",
        "def f[T]():\n    nonlocal T\n",
        "SyntaxError",
        "nonlocal binding not allowed for type parameter 'T'",
        Some([2, 5, 2, 15]),
    ),
    (
        "nonlocal-type-param-class",
        "class C[T]:\n    def f(self):\n        nonlocal T\n",
        "SyntaxError",
        "nonlocal binding not allowed for type parameter 'T'",
        Some([3, 9, 3, 19]),
    ),
    (
        "nonlocal-mangled",
        "class C:\n    def f(self):\n        nonlocal __x\n",
        "SyntaxError",
        "no binding for nonlocal '_C__x' found",
        Some([3, 9, 3, 21]),
    ),
    (
        "nonlocal-twice-directive",
        "def f():\n    def g():\n        nonlocal x\n        nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([3, 9, 3, 19]),
    ),
    (
        "nonlocal-type-param-in-class-body",
        "class C[T]:\n    nonlocal T\n",
        "SyntaxError",
        "nonlocal binding not allowed for type parameter 'T'",
        Some([2, 5, 2, 15]),
    ),
    (
        "first-seen-name-wins",
        "def f():\n    import a\n    nonlocal b\n    nonlocal a\n",
        "SyntaxError",
        "no binding for nonlocal 'a' found",
        Some([4, 5, 4, 15]),
    ),
    (
        "parent-error-before-child",
        "def f():\n    def g():\n        nonlocal x\n    nonlocal y\n",
        "SyntaxError",
        "no binding for nonlocal 'y' found",
        Some([4, 5, 4, 15]),
    ),
    (
        "first-sibling-error-wins",
        "def f():\n    def g():\n        nonlocal y\n    def h():\n        nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'y' found",
        Some([3, 9, 3, 19]),
    ),
    (
        "nonlocal-of-walrus-target-unbound",
        "def f():\n    def g():\n        nonlocal x\n        [(x := 1) for a in b]\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([3, 9, 3, 19]),
    ),
    (
        "nonlocal-in-comprehension-function",
        "def f():\n    [lambda: x for x in y]\n    def g():\n        nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([4, 9, 4, 19]),
    ),
    (
        "nonlocal-global-declared-around",
        "def f():\n    global x\n    def g():\n        nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([4, 9, 4, 19]),
    ),
    (
        "nonlocal-class-local-around",
        "def f():\n    class C:\n        x = 1\n        def g(self):\n            nonlocal x\n",
        "SyntaxError",
        "no binding for nonlocal 'x' found",
        Some([5, 13, 5, 23]),
    ),
];
