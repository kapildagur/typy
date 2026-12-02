//! Sources CPython compiles, which the checks pass: unpacking where it is allowed, loops
//! left through `finally`, generators, 21 open blocks, annotations CPython never compiles,
//! docstrings it encodes, and every source of the first two passes' tables.

use super::checked;

/// Each source with its name.
const CASES: [(&str, &str); 139] = [
    (
        "star-at-place-255",
        "[a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28, a29, a30, a31, a32, a33, a34, a35, a36, a37, a38, a39, a40, a41, a42, a43, a44, a45, a46, a47, a48, a49, a50, a51, a52, a53, a54, a55, a56, a57, a58, a59, a60, a61, a62, a63, a64, a65, a66, a67, a68, a69, a70, a71, a72, a73, a74, a75, a76, a77, a78, a79, a80, a81, a82, a83, a84, a85, a86, a87, a88, a89, a90, a91, a92, a93, a94, a95, a96, a97, a98, a99, a100, a101, a102, a103, a104, a105, a106, a107, a108, a109, a110, a111, a112, a113, a114, a115, a116, a117, a118, a119, a120, a121, a122, a123, a124, a125, a126, a127, a128, a129, a130, a131, a132, a133, a134, a135, a136, a137, a138, a139, a140, a141, a142, a143, a144, a145, a146, a147, a148, a149, a150, a151, a152, a153, a154, a155, a156, a157, a158, a159, a160, a161, a162, a163, a164, a165, a166, a167, a168, a169, a170, a171, a172, a173, a174, a175, a176, a177, a178, a179, a180, a181, a182, a183, a184, a185, a186, a187, a188, a189, a190, a191, a192, a193, a194, a195, a196, a197, a198, a199, a200, a201, a202, a203, a204, a205, a206, a207, a208, a209, a210, a211, a212, a213, a214, a215, a216, a217, a218, a219, a220, a221, a222, a223, a224, a225, a226, a227, a228, a229, a230, a231, a232, a233, a234, a235, a236, a237, a238, a239, a240, a241, a242, a243, a244, a245, a246, a247, a248, a249, a250, a251, a252, a253, a254, *b] = c\n",
    ),
    (
        "unpacking-in-comprehensions",
        "[*a for a in b]\n{*a for a in b}\n{**d for d in e}\n(*a for a in b)\n",
    ),
    (
        "starred-arguments",
        "f(*a, *b, **c, k=1)\nf(*a)\na.m(*b)\nprint(*a, sep='')\n",
    ),
    (
        "starred-annotations",
        "def f(*args: *Ts): pass\nclass C[*Ts = *tuple[int]]: pass\n",
    ),
    (
        "starred-subscripts-and-returns",
        "a[*b]\nx, *y = z\nfor x, *y in z: pass\ndef f():\n    return *a, b\n",
    ),
    (
        "loops-and-finally",
        "for x in y:\n    try:\n        break\n    finally:\n        pass\nwhile 1:\n    try:\n        continue\n    finally:\n        pass\n",
    ),
    (
        "break-in-finally-in-loop",
        "for x in y:\n    try:\n        pass\n    finally:\n        break\n",
    ),
    (
        "function-in-loop",
        "for x in y:\n    def f():\n        return\n    break\n",
    ),
    (
        "generators",
        "def f():\n    yield\n    yield from x\n    return 1\nasync def g():\n    yield\n    await x\n    return\nlambda: (yield)\n",
    ),
    (
        "twenty-one-loops",
        "for x in y:\n    for x in y:\n        for x in y:\n            for x in y:\n                for x in y:\n                    for x in y:\n                        for x in y:\n                            for x in y:\n                                for x in y:\n                                    for x in y:\n                                        for x in y:\n                                            for x in y:\n                                                for x in y:\n                                                    for x in y:\n                                                        for x in y:\n                                                            for x in y:\n                                                                for x in y:\n                                                                    for x in y:\n                                                                        for x in y:\n                                                                            for x in y:\n                                                                                for x in y:\n                                                                                    pass\n",
    ),
    (
        "twenty-loops-in-generator",
        "def f():\n    yield\n    for x in y:\n        for x in y:\n            for x in y:\n                for x in y:\n                    for x in y:\n                        for x in y:\n                            for x in y:\n                                for x in y:\n                                    for x in y:\n                                        for x in y:\n                                            for x in y:\n                                                for x in y:\n                                                    for x in y:\n                                                        for x in y:\n                                                            for x in y:\n                                                                for x in y:\n                                                                    for x in y:\n                                                                        for x in y:\n                                                                            for x in y:\n                                                                                for x in y:\n                                                                                    pass\n",
    ),
    (
        "future-annotations",
        "from __future__ import annotations\nx: f(k=1, k=2)\ndef f(a: f(k=1, k=2)) -> g(j=1, j=2): pass\nclass C:\n    y: f(k=1, k=2)\n",
    ),
    (
        "unevaluated-annotations",
        "def f():\n    x: f(k=1, k=2)\n    y: g(j=1, j=2) = 1\na.b: f(k=1, k=2)\n",
    ),
    (
        "docstrings",
        "\"doc\"\ndef f():\n    \"doc\\twith tab\"\nclass C:\n    \"doc\"\nb\"bytes\"\n",
    ),
    (
        "not-a-docstring",
        "x = 1\n\"\\ud800\"\nlambda: \"\\ud800\"\nf\"\\ud800\"\n",
    ),
    (
        "except-star",
        "try:\n    pass\nexcept* E:\n    pass\nexcept* F as e:\n    pass\nelse:\n    pass\nfinally:\n    pass\n",
    ),
    (
        "with-items",
        "with a as b, c as (d, *e):\n    pass\nasync def f():\n    async with a as b:\n        pass\n",
    ),
    (
        "match-cases",
        "match x:\n    case 1 if y:\n        pass\n    case _:\n        pass\n",
    ),
    ("empty", ""),
    (
        "constants-first",
        "1\ndef f():\n    b'x'\nclass C:\n    ...\n",
    ),
    ("annotated-subscripts", "a[1:2:3]: int\na[x, y:z]: int\n"),
    ("delete-sequences", "del (a, b)\ndel [c, d]\n"),
    (
        "bare-except-last",
        "try:\n    pass\nexcept E:\n    pass\nexcept:\n    pass\n",
    ),
    (
        "patterns-allowed",
        "match x:\n    case y if y:\n        pass\n    case [z]:\n        pass\n    case 1 | 2:\n        pass\n    case _:\n        pass\nmatch x:\n    case (y, z) | (z, y):\n        pass\n    case C(_, a=_):\n        pass\n    case [_, *_]:\n        pass\n    case {}:\n        pass\n    case {**rest}:\n        pass\n    case 1 | 2 | _:\n        pass\n",
    ),
    ("single-wildcard", "match x:\n    case _:\n        pass\n"),
    (
        "default-after-cases",
        "match x:\n    case 1:\n        pass\n    case _:\n        pass\n",
    ),
    (
        "star-at-place-255",
        "match x:\n    case [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28, a29, a30, a31, a32, a33, a34, a35, a36, a37, a38, a39, a40, a41, a42, a43, a44, a45, a46, a47, a48, a49, a50, a51, a52, a53, a54, a55, a56, a57, a58, a59, a60, a61, a62, a63, a64, a65, a66, a67, a68, a69, a70, a71, a72, a73, a74, a75, a76, a77, a78, a79, a80, a81, a82, a83, a84, a85, a86, a87, a88, a89, a90, a91, a92, a93, a94, a95, a96, a97, a98, a99, a100, a101, a102, a103, a104, a105, a106, a107, a108, a109, a110, a111, a112, a113, a114, a115, a116, a117, a118, a119, a120, a121, a122, a123, a124, a125, a126, a127, a128, a129, a130, a131, a132, a133, a134, a135, a136, a137, a138, a139, a140, a141, a142, a143, a144, a145, a146, a147, a148, a149, a150, a151, a152, a153, a154, a155, a156, a157, a158, a159, a160, a161, a162, a163, a164, a165, a166, a167, a168, a169, a170, a171, a172, a173, a174, a175, a176, a177, a178, a179, a180, a181, a182, a183, a184, a185, a186, a187, a188, a189, a190, a191, a192, a193, a194, a195, a196, a197, a198, a199, a200, a201, a202, a203, a204, a205, a206, a207, a208, a209, a210, a211, a212, a213, a214, a215, a216, a217, a218, a219, a220, a221, a222, a223, a224, a225, a226, a227, a228, a229, a230, a231, a232, a233, a234, a235, a236, a237, a238, a239, a240, a241, a242, a243, a244, a245, a246, a247, a248, a249, a250, a251, a252, a253, a254, *b]:\n        pass\n",
    ),
    (
        "star-wildcard-past-256",
        "match x:\n    case [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28, a29, a30, a31, a32, a33, a34, a35, a36, a37, a38, a39, a40, a41, a42, a43, a44, a45, a46, a47, a48, a49, a50, a51, a52, a53, a54, a55, a56, a57, a58, a59, a60, a61, a62, a63, a64, a65, a66, a67, a68, a69, a70, a71, a72, a73, a74, a75, a76, a77, a78, a79, a80, a81, a82, a83, a84, a85, a86, a87, a88, a89, a90, a91, a92, a93, a94, a95, a96, a97, a98, a99, a100, a101, a102, a103, a104, a105, a106, a107, a108, a109, a110, a111, a112, a113, a114, a115, a116, a117, a118, a119, a120, a121, a122, a123, a124, a125, a126, a127, a128, a129, a130, a131, a132, a133, a134, a135, a136, a137, a138, a139, a140, a141, a142, a143, a144, a145, a146, a147, a148, a149, a150, a151, a152, a153, a154, a155, a156, a157, a158, a159, a160, a161, a162, a163, a164, a165, a166, a167, a168, a169, a170, a171, a172, a173, a174, a175, a176, a177, a178, a179, a180, a181, a182, a183, a184, a185, a186, a187, a188, a189, a190, a191, a192, a193, a194, a195, a196, a197, a198, a199, a200, a201, a202, a203, a204, a205, a206, a207, a208, a209, a210, a211, a212, a213, a214, a215, a216, a217, a218, a219, a220, a221, a222, a223, a224, a225, a226, a227, a228, a229, a230, a231, a232, a233, a234, a235, a236, a237, a238, a239, a240, a241, a242, a243, a244, a245, a246, a247, a248, a249, a250, a251, a252, a253, a254, a255, a256, a257, a258, a259, a260, a261, a262, a263, a264, a265, a266, a267, a268, a269, a270, a271, a272, a273, a274, a275, a276, a277, a278, a279, a280, a281, a282, a283, a284, a285, a286, a287, a288, a289, a290, a291, a292, a293, a294, a295, a296, a297, a298, a299, *_]:\n        pass\n",
    ),
    (
        "distinct-keys",
        "match x:\n    case {9007199254740993: a, 9007199254740992.0: b, 1j: c, 1: d, 'a': e, b'a': f, None: g, -1: h, 2.5: i, -0.5-1j: j, K.a: k, K.a: l}:\n        pass\n",
    ),
    (
        "values-of-each-kind",
        "match x:\n    case -1:\n        pass\n    case 1.5:\n        pass\n    case -1.5j:\n        pass\n    case 1+2j:\n        pass\n    case 's':\n        pass\n    case b's':\n        pass\n    case None:\n        pass\n    case True:\n        pass\n    case K.a:\n        pass\n    case C():\n        pass\n    case []:\n        pass\n",
    ),
    (
        "first-pass-names-assign-delete",
        "x = y + z\ndel w\nx.a = v\nx[i] = u\n",
    ),
    (
        "first-pass-augmented-assignment",
        "x += 1\ndef f():\n    y += 1\n",
    ),
    (
        "first-pass-imports",
        "import a.b.c\nimport d as e\nfrom f import g, h as i\nfrom . import j\nfrom k import *\nimport l.m as n\n",
    ),
    (
        "first-pass-lazy-imports",
        "lazy import a\nlazy from b import c\n",
    ),
    ("first-pass-module-global", "global x\nx = 1\n"),
    (
        "first-pass-function-parameters",
        "@dec\ndef f(a, /, b, *c, d=one, e, **g):\n    return a\n",
    ),
    (
        "first-pass-nested-nonlocal-global",
        "def f():\n    x = 1\n    def g():\n        nonlocal x\n        global y\n        y = x\n    return g\n",
    ),
    (
        "first-pass-class-methods-super",
        "class C(B, metaclass=M):\n    attr = 1\n    def m(self):\n        return super().m()\n    def n(self):\n        return attr\n",
    ),
    (
        "first-pass-lambda",
        "f = lambda a, b=x, *c, d=y, **e: a + b + c\n",
    ),
    (
        "first-pass-lambda-in-default-and-decorator",
        "@(lambda f: f)\ndef g(a=lambda p: p): pass\n",
    ),
    (
        "first-pass-control-flow",
        "if a:\n    b = 1\nelif c:\n    pass\nelse:\n    d = 2\nwhile e:\n    break\nelse:\n    continue_ = 3\nfor f in g:\n    h = f\nelse:\n    i = 4\n",
    ),
    (
        "first-pass-with-try-raise-assert",
        "with a as b, c as (d, e):\n    pass\ntry:\n    f()\nexcept E as g:\n    raise X from g\nexcept (F, G):\n    pass\nelse:\n    h = 1\nfinally:\n    i = 2\nassert j, k\n",
    ),
    (
        "first-pass-try-star",
        "try:\n    a()\nexcept* E as b:\n    c = b\n",
    ),
    (
        "first-pass-async",
        "async def f(x):\n    await x\n    async for a in b:\n        pass\n    async with c as d:\n        pass\n",
    ),
    (
        "first-pass-generators",
        "def f():\n    yield a\n    yield\n    x = yield from b\n",
    ),
    (
        "first-pass-strings",
        "s = f'{a!r:>{b}} {c=}'\nt = t'{d} {e:{f}}'\n",
    ),
    (
        "first-pass-operators",
        "r = (a if b else c, not d, -e, f and g or h, i < j <= k, l[m:n:o], {p: q, **s}, {u}, [v, *w], x.y)\n",
    ),
    (
        "first-pass-walrus",
        "if (a := 1):\n    pass\ndef f():\n    if (b := 2):\n        return b\n",
    ),
    (
        "first-pass-match",
        "match subject:\n    case 1 | 2:\n        pass\n    case [a, *rest]:\n        pass\n    case {'k': v, **others}:\n        pass\n    case Point(x, y=yy) as p:\n        pass\n    case Value.const:\n        pass\n    case None:\n        pass\n    case _:\n        pass\n",
    ),
    (
        "first-pass-type-alias",
        "type A = list[B]\nclass C:\n    type D = dict[E, F]\n",
    ),
    (
        "first-pass-mangling",
        "class C:\n    __x = 1\n    import __m\n    def __f(self, __a, *, __k):\n        global __g\n        return self.__y, __a\n    class __D:\n        __z = 1\n",
    ),
    (
        "first-pass-debug-load",
        "print(__debug__)\ndef f():\n    return __debug__\n",
    ),
    (
        "first-pass-generator-expression",
        "def f(xs, k):\n    return (x * k for x in xs if x for y in x)\n",
    ),
    (
        "first-pass-generator-expression-module",
        "g = (a for a in b)\n",
    ),
    (
        "first-pass-async-generator-expression",
        "async def f(xs):\n    return (await x async for x in xs)\n",
    ),
    (
        "first-pass-module-annotations",
        "x: int = 1\ny: str\n(z): int\na.b: int\nc[0]: int = 2\n",
    ),
    (
        "first-pass-class-annotations",
        "class C:\n    x: int\n    if c:\n        y: str\n    def m(self, a: T) -> R: pass\n",
    ),
    (
        "first-pass-function-annotations-unevaluated",
        "def f():\n    x: Undefined\n    y: int = 1\n    z: (lambda: w) = 2\n",
    ),
    (
        "first-pass-future-annotations",
        "from __future__ import annotations\nx: A\nclass C:\n    y: B\n    def m(self, a: T) -> R: pass\ndef f(b: U): pass\n",
    ),
    (
        "first-pass-generic-function",
        "def f[T, *Ts, **P](x: T) -> T:\n    return x\n",
    ),
    (
        "first-pass-generic-function-defaults",
        "@d(T)\ndef f[T](a=T, *, b=2): pass\n",
    ),
    (
        "first-pass-generic-class",
        "class C[T: int, U: (str, bytes) = str](Base[T], metaclass=M):\n    x: T\n",
    ),
    (
        "first-pass-generic-in-class",
        "class O:\n    def m[T](self, a: T) -> T: pass\n    class C[U](B): pass\n    type A[V = int] = list[V]\n",
    ),
    (
        "first-pass-generic-class-mangling",
        "class C[__T](__Base):\n    def f[__U](self, a: __T, b: __U) -> __V: pass\n",
    ),
    (
        "first-pass-super-outside-class",
        "def f():\n    return super()\n",
    ),
    (
        "first-pass-conditional-annotations-module",
        "if a:\n    x: int\n",
    ),
    (
        "first-pass-calls-keywords",
        "f(a, b=c, **d)\nclass C(B, k=v, **kw): pass\n",
    ),
    (
        "first-pass-bare-raise",
        "def f():\n    try:\n        pass\n    except E:\n        raise\n",
    ),
    (
        "first-pass-await-in-generator-expression",
        "async def f(xs):\n    return (await x for x in xs)\n",
    ),
    (
        "first-pass-walrus-generator-function",
        "def f():\n    return ((y := x) for x in z)\n",
    ),
    (
        "first-pass-walrus-generator-global",
        "def f():\n    global y\n    return ((y := x) for x in z)\n",
    ),
    (
        "first-pass-walrus-generator-module",
        "g = ((y := x) for x in z)\n",
    ),
    (
        "first-pass-walrus-passes-annotation",
        "x: ((y := a) for a in b)\n",
    ),
    (
        "first-pass-annotated-not-simple-with-value",
        "(w): int = 3\n",
    ),
    (
        "second-pass-global-explicit",
        "def f():\n    global x\n    x = 1\n    return y\n",
    ),
    (
        "second-pass-global-module-declared",
        "global x\nx = 1\ndef f():\n    return x\n",
    ),
    (
        "second-pass-global-hides-binding-from-children",
        "def f():\n    global x\n    def g():\n        return x\n",
    ),
    (
        "second-pass-binding-hides-global-from-children",
        "def f():\n    global x\n    def g():\n        x = 1\n        def h():\n            return x\n",
    ),
    (
        "second-pass-nonlocal-free-and-cell",
        "def f():\n    x = 1\n    def g():\n        nonlocal x\n        x = 2\n    return g\n",
    ),
    (
        "second-pass-local-parameter-import",
        "def f(a, *b, **c):\n    import d\n    e = a\n    return b, c, d, e\n",
    ),
    (
        "second-pass-free-from-function",
        "def f():\n    x = 1\n    def g():\n        return x\n    return g\n",
    ),
    (
        "second-pass-free-passed-through",
        "def f():\n    x = 1\n    def g():\n        def h():\n            return x\n        return h\n",
    ),
    (
        "second-pass-free-through-lambda",
        "def f(x):\n    return lambda: lambda: x\n",
    ),
    (
        "second-pass-global-implicit",
        "x = 1\ndef f():\n    return x, len\n",
    ),
    ("second-pass-module-names", "import a\nb = 1\nprint(b)\n"),
    (
        "second-pass-class-locals-unseen-by-methods",
        "class C:\n    x = 1\n    def m(self):\n        return x\n",
    ),
    (
        "second-pass-class-in-function-free-class",
        "def f():\n    x = 1\n    class C:\n        x = 2\n        def m(self):\n            return x\n    return C\n",
    ),
    (
        "second-pass-class-reads-function-local",
        "def f():\n    x = 1\n    class C:\n        y = x\n    return C\n",
    ),
    (
        "second-pass-class-global-and-method",
        "def f():\n    x = 1\n    class C:\n        global x\n        def m(self):\n            return x\n    return C\n",
    ),
    (
        "second-pass-class-nonlocal",
        "def f():\n    x = 1\n    class C:\n        nonlocal x\n        x = 2\n    return C\n",
    ),
    (
        "second-pass-super-cell",
        "class C:\n    def m(self):\n        return super().m()\n",
    ),
    (
        "second-pass-super-in-nested-function",
        "class C:\n    def m(self):\n        def n():\n            return super()\n        return n\n",
    ),
    (
        "second-pass-class-dunder-class-used",
        "class C:\n    def m(self):\n        return __class__\n",
    ),
    (
        "second-pass-annotation-sees-class",
        "class C:\n    x: int\n    T = int\n    def m(self, a: T) -> x: pass\n",
    ),
    (
        "second-pass-annotation-class-global",
        "class C:\n    global T\n    def m(self, a: T): pass\n",
    ),
    (
        "second-pass-annotation-class-nonlocal",
        "def f():\n    T = 1\n    class C:\n        nonlocal T\n        def m(self, a: T): pass\n    return C\n",
    ),
    (
        "second-pass-annotation-class-nonlocal-assigned",
        "def f():\n    T = 1\n    class C:\n        nonlocal T\n        T = 2\n        def m(self, a: T): pass\n    return C\n",
    ),
    (
        "second-pass-global-hides-enclosing-binding",
        "def f():\n    x = 1\n    def g():\n        global x\n        def h():\n            return x\n",
    ),
    (
        "second-pass-nonlocal-of-rebound-type-param",
        "def f[T]():\n    def g():\n        T = 1\n        def h():\n            nonlocal T\n            T = 2\n",
    ),
    (
        "second-pass-class-entry-passed-to-type-variable",
        "def f():\n    U = 1\n    class C:\n        U = int\n        def m[T: U](self): pass\n",
    ),
    (
        "second-pass-annotation-function-local",
        "def f():\n    T = int\n    def g(a: T): pass\n    return g\n",
    ),
    (
        "second-pass-generic-function",
        "def f[T](a: T) -> T:\n    return a\n",
    ),
    (
        "second-pass-generic-class-in-class",
        "class O:\n    x = 1\n    class C[T: x](list[T]):\n        y = T\n",
    ),
    (
        "second-pass-generic-method-sees-class",
        "class C:\n    U = int\n    def m[T: U](self, a: T) -> U:\n        return super()\n",
    ),
    (
        "second-pass-type-alias-in-class",
        "class C:\n    T = int\n    type A[U] = dict[T, U]\n",
    ),
    (
        "second-pass-type-param-shadowed",
        "def f[T]():\n    def g():\n        T = 1\n        def h():\n            return T\n    return T\n",
    ),
    (
        "second-pass-type-param-free",
        "def f[T]():\n    def g():\n        return T\n    return g\n",
    ),
    (
        "second-pass-conditional-annotations-class",
        "class C:\n    if c:\n        x: int\n",
    ),
    (
        "second-pass-conditional-annotations-module",
        "if c:\n    x: int\n",
    ),
    (
        "second-pass-listcomp-in-function",
        "def f(xs):\n    return [x + y for x in xs]\n",
    ),
    ("second-pass-listcomp-at-module", "r = [x for x in y]\n"),
    (
        "second-pass-listcomp-binds-parent-local",
        "def f(xs):\n    x = 0\n    return [x for x in xs], x\n",
    ),
    (
        "second-pass-listcomp-cell",
        "def f(xs):\n    return [lambda: x for x in xs]\n",
    ),
    (
        "second-pass-listcomp-cell-parent-local",
        "def f(xs):\n    x = 0\n    return [lambda: x for x in xs], x\n",
    ),
    (
        "second-pass-listcomp-reads-cell-of-parent",
        "def f(xs):\n    k = 1\n    g = lambda: k\n    return [k * x for x in xs]\n",
    ),
    (
        "second-pass-listcomp-free-of-outer",
        "def f(k):\n    def g(xs):\n        return [k * x for x in xs]\n    return g\n",
    ),
    (
        "second-pass-listcomp-free-used-by-parent",
        "def f(k):\n    def g(xs):\n        k\n        return [k for x in xs]\n    return g\n",
    ),
    (
        "second-pass-listcomp-free-unused-by-parent",
        "def f(k):\n    def g(xs):\n        k = 2\n        return [k for x in xs]\n    return g\n",
    ),
    (
        "second-pass-listcomp-lambda-reads-parent",
        "def f(xs):\n    k = 1\n    return [lambda: k for x in xs]\n",
    ),
    (
        "second-pass-listcomp-nested",
        "def f(xss):\n    return [[y for y in xs] for xs in xss]\n",
    ),
    (
        "second-pass-listcomp-nested-cell",
        "def f(xss):\n    return [[lambda: (x, y) for y in xs] for x in xss]\n",
    ),
    (
        "second-pass-listcomp-walrus",
        "def f(xs):\n    return [(last := x) for x in xs], last\n",
    ),
    (
        "second-pass-listcomp-walrus-module",
        "r = [(last := x) for x in y]\n",
    ),
    (
        "second-pass-listcomp-in-class",
        "class C:\n    xs = [1]\n    ys = [x for x in xs]\n",
    ),
    (
        "second-pass-listcomp-in-class-reads-class-local",
        "class C:\n    k = 1\n    ys = [k for x in y]\n",
    ),
    (
        "second-pass-listcomp-in-class-super",
        "class C:\n    def m(self):\n        pass\n    ys = [super() for x in y]\n",
    ),
    (
        "second-pass-listcomp-in-class-lambda-super",
        "class C:\n    ys = [lambda: super() for x in y]\n",
    ),
    (
        "second-pass-listcomp-in-class-classdict",
        "class C:\n    ys = [x for x in y]\n    z: [a for a in b]\n",
    ),
    (
        "second-pass-listcomp-in-class-reads-function-local",
        "def f():\n    x = 1\n    class C:\n        y = [x for _ in z]\n",
    ),
    (
        "second-pass-listcomp-in-class-reads-name-both-bind",
        "def f():\n    x = 1\n    class C:\n        x = 2\n        y = [x for _ in z]\n",
    ),
    (
        "second-pass-nested-listcomp-cell-of-name-outer-reads",
        "def f(xss):\n    x = 1\n    return [[lambda: x for x in ys] + [x] for ys in xss]\n",
    ),
    (
        "second-pass-listcomp-in-method",
        "class C:\n    def m(self, xs):\n        return [super().f(x) for x in xs]\n",
    ),
    (
        "second-pass-set-and-dict-comprehensions",
        "def f(xs):\n    return {x for x in xs}, {x: y for x, y in xs}\n",
    ),
    (
        "second-pass-genexp-not-inlined",
        "def f(xs):\n    k = 1\n    return (k * x for x in xs)\n",
    ),
    (
        "second-pass-listcomp-in-annotation-in-class",
        "class C:\n    x: [a for a in b]\n",
    ),
    (
        "second-pass-listcomp-in-type-param-in-class",
        "class C:\n    def m[T: [a for a in b]](self): pass\n",
    ),
    (
        "second-pass-comprehension-children-spliced",
        "def f(xs):\n    return [(lambda: x) for x in xs], [(lambda: y) for y in xs]\n",
    ),
    (
        "second-pass-later-child-sees-inlined-name",
        "class C:\n    [x for x in y]\n    def m[T: x](self): pass\n",
    ),
    (
        "second-pass-siblings-copy-their-sets",
        "def f():\n    def g():\n        global x\n    def h():\n        return x\n    x = 1\n",
    ),
];

#[test]
fn each_source_cpython_compiles_passes_the_checks() {
    let refused: Vec<String> = CASES
        .iter()
        .filter_map(|&(name, source)| {
            checked(source)
                .err()
                .map(|error| format!("{name}: {error}"))
        })
        .collect();
    assert!(
        refused.is_empty(),
        "{} of {} refused:\n{}",
        refused.len(),
        CASES.len(),
        refused.join("\n")
    );
}
