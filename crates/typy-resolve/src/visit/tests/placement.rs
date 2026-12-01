//! The errors CPython's first pass raises for expressions and statements where the
//! language does not allow them: the walrus in comprehensions, annotations and type
//! scopes, `yield` and `await`, asynchronous code, and imports, from CPython 3.15's
//! catalogue of errors after parsing.

use super::first_pass_error;

/// Each source with the error CPython's first pass raises for it: its message, and its
/// place as CPython gives it, line, offset, end line and end offset, offsets in bytes.
const CASES: [(&str, &str, &str, [i64; 4]); 93] = [
    (
        "walrus-rebind-iter",
        "[(x := 1) for x in y]\n",
        "assignment expression cannot rebind comprehension iteration variable 'x'",
        [1, 3, 1, 4],
    ),
    (
        "walrus-rebind-iter-nested-target",
        "[(x := 1) for (x, z) in y]\n",
        "assignment expression cannot rebind comprehension iteration variable 'x'",
        [1, 3, 1, 4],
    ),
    (
        "walrus-inner-loop",
        "[(j := 0) for i in y for j in z]\n",
        "assignment expression cannot rebind comprehension iteration variable 'j'",
        [1, 3, 1, 4],
    ),
    (
        "walrus-iterable",
        "[x for x in (y := [1])]\n",
        "assignment expression cannot be used in a comprehension iterable expression",
        [1, 14, 1, 22],
    ),
    (
        "walrus-iterable-inner",
        "[x for y in z for x in (w := y)]\n",
        "assignment expression cannot be used in a comprehension iterable expression",
        [1, 25, 1, 31],
    ),
    (
        "walrus-iterable-lambda",
        "[x for x in (lambda: (y := 1))()]\n",
        "assignment expression cannot be used in a comprehension iterable expression",
        [1, 23, 1, 29],
    ),
    (
        "walrus-class",
        "class C:\n    [(y := 1) for x in z]\n",
        "assignment expression within a comprehension cannot be used in a class body",
        [2, 7, 2, 8],
    ),
    (
        "walrus-typevar-bound",
        "def f[T: [(x := 1) for y in z]]():\n    pass\n",
        "assignment expression within a comprehension cannot be used in a TypeVar bound",
        [1, 12, 1, 13],
    ),
    (
        "walrus-type-alias",
        "type A = [(x := 1) for y in z]\n",
        "assignment expression within a comprehension cannot be used in a type alias",
        [1, 12, 1, 13],
    ),
    (
        "walrus-generic-bases",
        "class C[T]([(x := 1) for y in z]):\n    pass\n",
        "assignment expression within a comprehension cannot be used within the definition of a generic",
        [1, 14, 1, 15],
    ),
    (
        "named-annotation",
        "def f(x: (y := 1)):\n    pass\n",
        "named expression cannot be used within an annotation",
        [1, 11, 1, 17],
    ),
    (
        "named-annotation-module",
        "x: (y := 1)\n",
        "named expression cannot be used within an annotation",
        [1, 5, 1, 11],
    ),
    (
        "yield-annotation",
        "x: (yield)\n",
        "yield expression cannot be used within an annotation",
        [1, 5, 1, 10],
    ),
    (
        "yield-annotation-future",
        "from __future__ import annotations\nx: (yield)\n",
        "yield expression cannot be used within an annotation",
        [2, 5, 2, 10],
    ),
    (
        "yield-annotation-local",
        "def f():\n    x: (yield) = 1\n",
        "yield expression cannot be used within an annotation",
        [2, 9, 2, 14],
    ),
    (
        "yield-annotation-return",
        "def f() -> (yield):\n    pass\n",
        "yield expression cannot be used within an annotation",
        [1, 13, 1, 18],
    ),
    (
        "yield-from-annotation",
        "def f(x: (yield from y)):\n    pass\n",
        "yield expression cannot be used within an annotation",
        [1, 11, 1, 23],
    ),
    (
        "await-annotation",
        "async def f(x: (await y)):\n    pass\n",
        "await expression cannot be used within an annotation",
        [1, 17, 1, 24],
    ),
    (
        "yield-typevar-bound",
        "def f[T: (yield)]():\n    pass\n",
        "yield expression cannot be used within a TypeVar bound",
        [1, 11, 1, 16],
    ),
    (
        "named-typevar-bound",
        "def f[T: (x := 1)]():\n    pass\n",
        "named expression cannot be used within a TypeVar bound",
        [1, 11, 1, 17],
    ),
    (
        "yield-typevar-constraint",
        "def f[T: (int, (yield))]():\n    pass\n",
        "yield expression cannot be used within a TypeVar constraint",
        [1, 17, 1, 22],
    ),
    (
        "yield-typevar-default",
        "def f[T = (yield)]():\n    pass\n",
        "yield expression cannot be used within a TypeVar default",
        [1, 12, 1, 17],
    ),
    (
        "yield-typevartuple-default",
        "def f[*Ts = (yield)]():\n    pass\n",
        "yield expression cannot be used within a TypeVarTuple default",
        [1, 14, 1, 19],
    ),
    (
        "yield-paramspec-default",
        "def f[**P = (yield)]():\n    pass\n",
        "yield expression cannot be used within a ParamSpec default",
        [1, 14, 1, 19],
    ),
    (
        "yield-type-alias",
        "type A = (yield)\n",
        "yield expression cannot be used within a type alias",
        [1, 11, 1, 16],
    ),
    (
        "await-type-alias",
        "type A = await x\n",
        "await expression cannot be used within a type alias",
        [1, 10, 1, 17],
    ),
    (
        "yield-generic-bases",
        "class C[T]((yield)):\n    pass\n",
        "yield expression cannot be used within the definition of a generic",
        [1, 13, 1, 18],
    ),
    (
        "await-generic-bases",
        "class C[T](await x):\n    pass\n",
        "await expression cannot be used within the definition of a generic",
        [1, 12, 1, 19],
    ),
    (
        "named-generic-bases",
        "class C[T]((x := 1)):\n    pass\n",
        "named expression cannot be used within the definition of a generic",
        [1, 13, 1, 19],
    ),
    (
        "yield-generic-annotation",
        "def f[T](x: (yield)):\n    pass\n",
        "yield expression cannot be used within an annotation",
        [1, 14, 1, 19],
    ),
    (
        "yield-listcomp",
        "def f():\n    [(yield) for x in y]\n",
        "'yield' inside list comprehension",
        [2, 7, 2, 12],
    ),
    (
        "yield-setcomp",
        "def f():\n    {(yield) for x in y}\n",
        "'yield' inside set comprehension",
        [2, 7, 2, 12],
    ),
    (
        "yield-dictcomp",
        "def f():\n    {(yield): 1 for x in y}\n",
        "'yield' inside dict comprehension",
        [2, 7, 2, 12],
    ),
    (
        "yield-genexp",
        "def f():\n    ((yield) for x in y)\n",
        "'yield' inside generator expression",
        [2, 7, 2, 12],
    ),
    (
        "yield-from-listcomp",
        "def f():\n    [(yield from x) for x in y]\n",
        "'yield' inside list comprehension",
        [2, 7, 2, 19],
    ),
    (
        "yield-comprehension-module",
        "[(yield) for x in y]\n",
        "'yield' inside list comprehension",
        [1, 3, 1, 8],
    ),
    (
        "await-module",
        "await x\n",
        "'await' outside function",
        [1, 1, 1, 8],
    ),
    (
        "await-class",
        "class C:\n    await x\n",
        "'await' outside function",
        [2, 5, 2, 12],
    ),
    (
        "await-function",
        "def f():\n    await x\n",
        "'await' outside async function",
        [2, 5, 2, 12],
    ),
    (
        "await-lambda",
        "lambda: await x\n",
        "'await' outside async function",
        [1, 9, 1, 16],
    ),
    (
        "await-lambda-in-async",
        "async def f():\n    lambda: await x\n",
        "'await' outside async function",
        [2, 13, 2, 20],
    ),
    (
        "await-comprehension-in-function",
        "def f():\n    [await x for y in z]\n",
        "asynchronous comprehension outside of an asynchronous function",
        [2, 5, 2, 25],
    ),
    (
        "await-comprehension-module",
        "[await x for y in z]\n",
        "asynchronous comprehension outside of an asynchronous function",
        [1, 1, 1, 21],
    ),
    (
        "async-with-function",
        "def f():\n    async with x:\n        pass\n",
        "'async with' outside async function",
        [2, 5, 3, 13],
    ),
    (
        "async-with-module",
        "async with x:\n    pass\n",
        "'async with' outside async function",
        [1, 1, 2, 9],
    ),
    (
        "async-for-function",
        "def f():\n    async for x in y:\n        pass\n",
        "'async for' outside async function",
        [2, 5, 3, 13],
    ),
    (
        "async-for-module",
        "async for x in y:\n    pass\n",
        "'async for' outside async function",
        [1, 1, 2, 9],
    ),
    (
        "async-for-class",
        "class C:\n    async for x in y:\n        pass\n",
        "'async for' outside async function",
        [2, 5, 3, 13],
    ),
    (
        "async-comprehension-function",
        "def f():\n    [x async for x in y]\n",
        "asynchronous comprehension outside of an asynchronous function",
        [2, 5, 2, 25],
    ),
    (
        "async-comprehension-module",
        "[x async for x in y]\n",
        "asynchronous comprehension outside of an asynchronous function",
        [1, 1, 1, 21],
    ),
    (
        "async-comprehension-nested",
        "def f():\n    [[x async for x in y] for z in w]\n",
        "asynchronous comprehension outside of an asynchronous function",
        [2, 5, 2, 38],
    ),
    (
        "async-comprehension-inner-generator",
        "def f():\n    [x for y in z async for x in y]\n",
        "asynchronous comprehension outside of an asynchronous function",
        [2, 5, 2, 36],
    ),
    (
        "import-star-function",
        "def f():\n    from x import *\n",
        "import * only allowed at module level",
        [2, 19, 2, 20],
    ),
    (
        "import-star-class",
        "class C:\n    from x import *\n",
        "import * only allowed at module level",
        [2, 19, 2, 20],
    ),
    (
        "lazy-import-function",
        "def f():\n    lazy import x\n",
        "lazy import not allowed inside functions",
        [2, 5, 2, 18],
    ),
    (
        "lazy-import-async-function",
        "async def f():\n    lazy import x\n",
        "lazy import not allowed inside functions",
        [2, 5, 2, 18],
    ),
    (
        "lazy-import-class",
        "class C:\n    lazy import x\n",
        "lazy import not allowed inside classes",
        [2, 5, 2, 18],
    ),
    (
        "lazy-import-try",
        "try:\n    lazy import x\nexcept E:\n    pass\n",
        "lazy import not allowed inside try/except blocks",
        [2, 5, 2, 18],
    ),
    (
        "lazy-import-except",
        "try:\n    pass\nexcept E:\n    lazy import x\n",
        "lazy import not allowed inside try/except blocks",
        [4, 5, 4, 18],
    ),
    (
        "lazy-import-finally",
        "try:\n    pass\nfinally:\n    lazy import x\n",
        "lazy import not allowed inside try/except blocks",
        [4, 5, 4, 18],
    ),
    (
        "lazy-import-else",
        "try:\n    pass\nexcept E:\n    pass\nelse:\n    lazy import x\n",
        "lazy import not allowed inside try/except blocks",
        [6, 5, 6, 18],
    ),
    (
        "lazy-import-trystar",
        "try:\n    lazy import x\nexcept* E:\n    pass\n",
        "lazy import not allowed inside try/except blocks",
        [2, 5, 2, 18],
    ),
    (
        "lazy-from-function",
        "def f():\n    lazy from x import y\n",
        "lazy from ... import not allowed inside functions",
        [2, 5, 2, 25],
    ),
    (
        "lazy-from-class",
        "class C:\n    lazy from x import y\n",
        "lazy from ... import not allowed inside classes",
        [2, 5, 2, 25],
    ),
    (
        "lazy-from-try",
        "try:\n    lazy from x import y\nexcept E:\n    pass\n",
        "lazy from ... import not allowed inside try/except blocks",
        [2, 5, 2, 25],
    ),
    (
        "lazy-from-star",
        "lazy from x import *\n",
        "lazy from ... import * is not allowed",
        [1, 1, 1, 21],
    ),
    (
        "lazy-from-star-function",
        "def f():\n    lazy from x import *\n",
        "lazy from ... import not allowed inside functions",
        [2, 5, 2, 25],
    ),
    (
        "walrus-outer-iter-var",
        "[[(x := 1) for y in z] for x in w]\n",
        "assignment expression cannot rebind comprehension iteration variable 'x'",
        [1, 4, 1, 5],
    ),
    (
        "walrus-inner-iterable-in-outer-body",
        "[[y for y in (x := z)] for w in v]\n",
        "assignment expression cannot be used in a comprehension iterable expression",
        [1, 15, 1, 21],
    ),
    (
        "walrus-class-in-function",
        "def f():\n    class C:\n        [(x := 1) for y in z]\n",
        "assignment expression within a comprehension cannot be used in a class body",
        [3, 11, 3, 12],
    ),
    (
        "walrus-comprehension-class-annotation",
        "class C:\n    x: [(y := 1) for z in w]\n",
        "assignment expression within a comprehension cannot be used in a class body",
        [2, 10, 2, 11],
    ),
    (
        "walrus-comprehension-type-param-default",
        "def f[T = [(x := 1) for y in z]]():\n    pass\n",
        "assignment expression within a comprehension cannot be used in a TypeVar bound",
        [1, 13, 1, 14],
    ),
    (
        "await-in-class-in-async",
        "async def f():\n    class C:\n        await x\n",
        "'await' outside function",
        [3, 9, 3, 16],
    ),
    (
        "async-comprehension-in-def-in-async",
        "async def f():\n    def g():\n        [await x for y in z]\n",
        "asynchronous comprehension outside of an asynchronous function",
        [3, 9, 3, 29],
    ),
    (
        "debug-in-comprehension-iter",
        "[x for x in (__debug__ := 1)]\n",
        "assignment expression cannot be used in a comprehension iterable expression",
        [1, 14, 1, 28],
    ),
    (
        "debug-nonlocal-ok",
        "def f():\n    __debug__ = 1\n",
        "cannot assign to __debug__",
        [2, 5, 2, 14],
    ),
    (
        "global-after-for-target",
        "def f():\n    for x in y:\n        pass\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [4, 5, 4, 13],
    ),
    (
        "global-after-with-target",
        "def f():\n    with y as x:\n        pass\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [4, 5, 4, 13],
    ),
    (
        "global-after-except-name",
        "def f():\n    try:\n        pass\n    except E as x:\n        pass\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [6, 5, 6, 13],
    ),
    (
        "global-after-walrus",
        "def f():\n    (x := 1)\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-match-capture",
        "def f():\n    match y:\n        case x:\n            pass\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [5, 5, 5, 13],
    ),
    (
        "global-after-class",
        "def f():\n    class x:\n        pass\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [4, 5, 4, 13],
    ),
    (
        "global-after-type-alias",
        "def f():\n    type x = int\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-walrus-in-comprehension",
        "def f():\n    [(x := 1) for y in z]\n    global x\n",
        "name 'x' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "global-after-super",
        "class C:\n    def f(self):\n        super()\n        global __class__\n",
        "name '__class__' is used prior to global declaration",
        [4, 9, 4, 25],
    ),
    (
        "global-param-lambda-n/a",
        "def f(x):\n    lambda: x\n    global x\n",
        "name 'x' is parameter and global",
        [3, 5, 3, 13],
    ),
    (
        "duplicate-param-normalized",
        "def f(\u{2160}, I):\n    pass\n",
        "duplicate parameter 'I' in function definition",
        [1, 12, 1, 13],
    ),
    (
        "global-normalized",
        "def f():\n    \u{2160} = 1\n    global I\n",
        "name 'I' is assigned to before global declaration",
        [3, 5, 3, 13],
    ),
    (
        "walrus-inner-loop-from-condition",
        "[i for i in y if (j := i) for j in z]\n",
        "comprehension inner loop cannot rebind assignment expression target 'j'",
        [1, 31, 1, 32],
    ),
    (
        "named-typevar-constraint",
        "def f[T: (int, (x := 1))]():\n    pass\n",
        "named expression cannot be used within a TypeVar constraint",
        [1, 17, 1, 23],
    ),
    (
        "named-typevar-default",
        "def f[T = (x := 1)]():\n    pass\n",
        "named expression cannot be used within a TypeVar default",
        [1, 12, 1, 18],
    ),
    (
        "await-typevar-bound",
        "async def f():\n    def g[T: (await x)]():\n        pass\n",
        "await expression cannot be used within a TypeVar bound",
        [2, 15, 2, 22],
    ),
    (
        "named-type-alias",
        "type A = (x := 1)\n",
        "named expression cannot be used within a type alias",
        [1, 11, 1, 17],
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
