//! Sources CPython compiles that stand beside one it refuses, from CPython 3.15's
//! catalogue of errors after parsing: 21 open blocks, a star after 255 targets and `*_`
//! after 256 patterns, `global` and `nonlocal` after uses CPython allows, starred and
//! asynchronous code where it may stand, and sources CPython compiles with a warning, such
//! as `x is 1` and a `return` in a `finally` body, whose warnings DIA-11 reports in 0.7.

use super::Accepted;

/// Each source with its name.
pub(crate) const CASES: [Accepted; 128] = [
    (
        "future-after-docstring-ok",
        "\"\"\"doc\"\"\"\nfrom __future__ import annotations\n",
    ),
    (
        "future-two-leading-ok",
        "from __future__ import annotations\nfrom __future__ import division\n",
    ),
    ("global-module-annot-after-ok", "global x\nx: int\n"),
    (
        "global-after-import",
        "def f():\n    import x\n    global x\n",
    ),
    ("debug-global", "def f():\n    global __debug__\n"),
    ("debug-load-ok", "print(__debug__)\n"),
    (
        "walrus-global-in-comprehension",
        "def f():\n    global x\n    [(x := 1) for y in z]\n",
    ),
    (
        "await-genexp-in-function-ok",
        "def f():\n    (await x for y in z)\n",
    ),
    ("async-genexp-ok", "def f():\n    (x async for x in y)\n"),
    ("lazy-import-with-ok", "with x:\n    lazy import y\n"),
    ("lazy-import-if-ok", "if x:\n    lazy import y\n"),
    (
        "nonlocal-late-binding-ok",
        "def f():\n    def g():\n        nonlocal x\n    x = 1\n",
    ),
    (
        "nonlocal-in-class-ok",
        "def f():\n    x = 1\n    class C:\n        nonlocal x\n",
    ),
    (
        "return-none-async-generator-ok",
        "async def f():\n    yield 1\n    return\n",
    ),
    (
        "break-except-star-loop-ok",
        "try:\n    pass\nexcept* E:\n    for x in y:\n        break\n",
    ),
    (
        "yield-from-async-lambda-ok",
        "async def f():\n    lambda: (yield from x)\n",
    ),
    ("yield-lambda-ok", "lambda: (yield)\n"),
    ("starred-load-subscript-ok", "x[*a]\n"),
    (
        "star-after-255-ok",
        "a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28, a29, a30, a31, a32, a33, a34, a35, a36, a37, a38, a39, a40, a41, a42, a43, a44, a45, a46, a47, a48, a49, a50, a51, a52, a53, a54, a55, a56, a57, a58, a59, a60, a61, a62, a63, a64, a65, a66, a67, a68, a69, a70, a71, a72, a73, a74, a75, a76, a77, a78, a79, a80, a81, a82, a83, a84, a85, a86, a87, a88, a89, a90, a91, a92, a93, a94, a95, a96, a97, a98, a99, a100, a101, a102, a103, a104, a105, a106, a107, a108, a109, a110, a111, a112, a113, a114, a115, a116, a117, a118, a119, a120, a121, a122, a123, a124, a125, a126, a127, a128, a129, a130, a131, a132, a133, a134, a135, a136, a137, a138, a139, a140, a141, a142, a143, a144, a145, a146, a147, a148, a149, a150, a151, a152, a153, a154, a155, a156, a157, a158, a159, a160, a161, a162, a163, a164, a165, a166, a167, a168, a169, a170, a171, a172, a173, a174, a175, a176, a177, a178, a179, a180, a181, a182, a183, a184, a185, a186, a187, a188, a189, a190, a191, a192, a193, a194, a195, a196, a197, a198, a199, a200, a201, a202, a203, a204, a205, a206, a207, a208, a209, a210, a211, a212, a213, a214, a215, a216, a217, a218, a219, a220, a221, a222, a223, a224, a225, a226, a227, a228, a229, a230, a231, a232, a233, a234, a235, a236, a237, a238, a239, a240, a241, a242, a243, a244, a245, a246, a247, a248, a249, a250, a251, a252, a253, a254, *b = c\n",
    ),
    (
        "match-capture-guarded-ok",
        "match x:\n    case a if a:\n        pass\n    case 1:\n        pass\n",
    ),
    (
        "match-or-reordered-ok",
        "match x:\n    case [a, b] | [b, a]:\n        pass\n",
    ),
    (
        "match-duplicate-attribute-key-ok",
        "match x:\n    case {a.b: c, a.b: d}:\n        pass\n",
    ),
    (
        "match-too-many-before-star-wildcard-ok",
        "match x:\n    case [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28, a29, a30, a31, a32, a33, a34, a35, a36, a37, a38, a39, a40, a41, a42, a43, a44, a45, a46, a47, a48, a49, a50, a51, a52, a53, a54, a55, a56, a57, a58, a59, a60, a61, a62, a63, a64, a65, a66, a67, a68, a69, a70, a71, a72, a73, a74, a75, a76, a77, a78, a79, a80, a81, a82, a83, a84, a85, a86, a87, a88, a89, a90, a91, a92, a93, a94, a95, a96, a97, a98, a99, a100, a101, a102, a103, a104, a105, a106, a107, a108, a109, a110, a111, a112, a113, a114, a115, a116, a117, a118, a119, a120, a121, a122, a123, a124, a125, a126, a127, a128, a129, a130, a131, a132, a133, a134, a135, a136, a137, a138, a139, a140, a141, a142, a143, a144, a145, a146, a147, a148, a149, a150, a151, a152, a153, a154, a155, a156, a157, a158, a159, a160, a161, a162, a163, a164, a165, a166, a167, a168, a169, a170, a171, a172, a173, a174, a175, a176, a177, a178, a179, a180, a181, a182, a183, a184, a185, a186, a187, a188, a189, a190, a191, a192, a193, a194, a195, a196, a197, a198, a199, a200, a201, a202, a203, a204, a205, a206, a207, a208, a209, a210, a211, a212, a213, a214, a215, a216, a217, a218, a219, a220, a221, a222, a223, a224, a225, a226, a227, a228, a229, a230, a231, a232, a233, a234, a235, a236, a237, a238, a239, a240, a241, a242, a243, a244, a245, a246, a247, a248, a249, a250, a251, a252, a253, a254, a255, *_]:\n        pass\n",
    ),
    (
        "nested-blocks-for",
        "for x0 in y:\n    for x1 in y:\n        for x2 in y:\n            for x3 in y:\n                for x4 in y:\n                    for x5 in y:\n                        for x6 in y:\n                            for x7 in y:\n                                for x8 in y:\n                                    for x9 in y:\n                                        for x10 in y:\n                                            for x11 in y:\n                                                for x12 in y:\n                                                    for x13 in y:\n                                                        for x14 in y:\n                                                            for x15 in y:\n                                                                for x16 in y:\n                                                                    for x17 in y:\n                                                                        for x18 in y:\n                                                                            for x19 in y:\n                                                                                for x20 in y:\n                                                                                    pass\n",
    ),
    (
        "nested-blocks-for-20-ok",
        "for x0 in y:\n    for x1 in y:\n        for x2 in y:\n            for x3 in y:\n                for x4 in y:\n                    for x5 in y:\n                        for x6 in y:\n                            for x7 in y:\n                                for x8 in y:\n                                    for x9 in y:\n                                        for x10 in y:\n                                            for x11 in y:\n                                                for x12 in y:\n                                                    for x13 in y:\n                                                        for x14 in y:\n                                                            for x15 in y:\n                                                                for x16 in y:\n                                                                    for x17 in y:\n                                                                        for x18 in y:\n                                                                            for x19 in y:\n                                                                                pass\n",
    ),
    (
        "nested-blocks-while",
        "while x:\n    while x:\n        while x:\n            while x:\n                while x:\n                    while x:\n                        while x:\n                            while x:\n                                while x:\n                                    while x:\n                                        while x:\n                                            while x:\n                                                while x:\n                                                    while x:\n                                                        while x:\n                                                            while x:\n                                                                while x:\n                                                                    while x:\n                                                                        while x:\n                                                                            while x:\n                                                                                while x:\n                                                                                    pass\n",
    ),
    (
        "nested-blocks-with",
        "with x:\n    with x:\n        with x:\n            with x:\n                with x:\n                    with x:\n                        with x:\n                            with x:\n                                with x:\n                                    with x:\n                                        with x:\n                                            with x:\n                                                with x:\n                                                    with x:\n                                                        with x:\n                                                            with x:\n                                                                with x:\n                                                                    with x:\n                                                                        with x:\n                                                                            with x:\n                                                                                with x:\n                                                                                    pass\n",
    ),
    (
        "nested-blocks-generator",
        "def f():\n    yield\n    for x0 in y:\n        for x1 in y:\n            for x2 in y:\n                for x3 in y:\n                    for x4 in y:\n                        for x5 in y:\n                            for x6 in y:\n                                for x7 in y:\n                                    for x8 in y:\n                                        for x9 in y:\n                                            for x10 in y:\n                                                for x11 in y:\n                                                    for x12 in y:\n                                                        for x13 in y:\n                                                            for x14 in y:\n                                                                for x15 in y:\n                                                                    for x16 in y:\n                                                                        for x17 in y:\n                                                                            for x18 in y:\n                                                                                for x19 in y:\n                                                                                    pass\n",
    ),
    (
        "nested-blocks-finally",
        "try:\n    pass\nfinally:\n    try:\n        pass\n    finally:\n        try:\n            pass\n        finally:\n            try:\n                pass\n            finally:\n                try:\n                    pass\n                finally:\n                    try:\n                        pass\n                    finally:\n                        try:\n                            pass\n                        finally:\n                            try:\n                                pass\n                            finally:\n                                try:\n                                    pass\n                                finally:\n                                    try:\n                                        pass\n                                    finally:\n                                        try:\n                                            pass\n                                        finally:\n                                            try:\n                                                pass\n                                            finally:\n                                                try:\n                                                    pass\n                                                finally:\n                                                    try:\n                                                        pass\n                                                    finally:\n                                                        try:\n                                                            pass\n                                                        finally:\n                                                            try:\n                                                                pass\n                                                            finally:\n                                                                try:\n                                                                    pass\n                                                                finally:\n                                                                    try:\n                                                                        pass\n                                                                    finally:\n                                                                        try:\n                                                                            pass\n                                                                        finally:\n                                                                            try:\n                                                                                pass\n                                                                            finally:\n                                                                                try:\n                                                                                    pass\n                                                                                finally:\n                                                                                    pass\n",
    ),
    (
        "finally-return",
        "def f():\n    try:\n        pass\n    finally:\n        return\n",
    ),
    (
        "finally-continue",
        "for x in y:\n    try:\n        pass\n    finally:\n        continue\n",
    ),
    (
        "finally-inner-loop-ok",
        "for x in y:\n    try:\n        pass\n    finally:\n        for z in w:\n            break\n",
    ),
    (
        "finally-inner-def-ok",
        "try:\n    pass\nfinally:\n    def g():\n        return\n",
    ),
    (
        "finally-trystar-return",
        "def f():\n    try:\n        pass\n    except* E:\n        pass\n    finally:\n        return\n",
    ),
    ("is-literal", "x is 1\n"),
    ("is-not-literal", "x is not 'a'\n"),
    ("is-literal-left", "1 is x\n"),
    ("is-literal-tuple", "x is (1, 2)\n"),
    ("is-literal-chain", "x is y is 1\n"),
    ("is-none-ok", "x is None\n"),
    ("is-literal-if", "if x is 1:\n    pass\n"),
    ("assert-tuple", "assert (x, 'msg')\n"),
    ("assert-constant-tuple", "assert (1, 2)\n"),
    ("not-callable-int", "1()\n"),
    ("not-callable-tuple", "(1, 2)()\n"),
    ("not-callable-list", "[1, 2]()\n"),
    ("not-callable-fstring", "f'x'()\n"),
    ("not-callable-tstring", "t'x'()\n"),
    ("not-callable-none", "None()\n"),
    ("not-subscriptable-int", "1[0]\n"),
    ("not-subscriptable-set", "{1, 2}[0]\n"),
    ("not-subscriptable-lambda", "(lambda: 0)[0]\n"),
    ("not-subscriptable-tstring", "t'x'[0]\n"),
    ("indices-list-str", "[1, 2]['a']\n"),
    ("indices-str-float", "'abc'[1.0]\n"),
    ("indices-tuple-tuple", "(1, 2)[(1, 2)]\n"),
    ("indices-fstring-str", "f'x'['a']\n"),
    ("indices-ok-int", "[1, 2][0]\n"),
    ("subscript-store-ok", "(1, 2)['a'] = 1\n"),
    (
        "walrus-lambda-in-comprehension-ok",
        "[lambda: (x := 1) for y in z]\n",
    ),
    (
        "walrus-comprehension-module-annotation",
        "x: [(y := 1) for z in w]\n",
    ),
    (
        "walrus-comprehension-argument-annotation",
        "def f(x: [(y := 1) for z in w]):\n    pass\n",
    ),
    (
        "walrus-comprehension-local-annotation",
        "def f():\n    x: [(y := 1) for z in w]\n",
    ),
    (
        "walrus-comprehension-function-in-generic-class",
        "class C[T]:\n    def f(self):\n        [(x := 1) for y in z]\n",
    ),
    (
        "await-genexp-class-ok",
        "class C:\n    (await x for y in z)\n",
    ),
    ("async-genexp-module-ok", "(x async for x in y)\n"),
    (
        "lambda-yield-in-typevar-bound-ok",
        "def f[T: (lambda: (yield))]():\n    pass\n",
    ),
    ("unpack-in-listcomp", "[*x for x in y]\n"),
    ("unpack-in-dictcomp", "{**x for x in y}\n"),
    ("unpack-in-genexp", "(*x for x in y)\n"),
    ("unpack-in-setcomp", "{*x for x in y}\n"),
    ("import-star-in-if-ok", "if x:\n    from y import *\n"),
    (
        "import-star-in-try-ok",
        "try:\n    from y import *\nexcept E:\n    pass\n",
    ),
    (
        "global-after-import-from",
        "def f():\n    from y import x\n    global x\n",
    ),
    (
        "global-after-use-in-nested",
        "def f():\n    def g():\n        x\n    global x\n",
    ),
    (
        "global-after-use-in-comprehension",
        "def f():\n    [x for y in z]\n    global x\n",
    ),
    (
        "nonlocal-after-import",
        "def f():\n    x = 1\n    def g():\n        import x\n        nonlocal x\n",
    ),
    (
        "match-duplicate-key-string-and-bytes-ok",
        "match x:\n    case {'a': a, b'a': b}:\n        pass\n",
    ),
    (
        "match-irrefutable-guard-last-ok",
        "match x:\n    case 1:\n        pass\n    case a if a:\n        pass\n",
    ),
    ("starred-in-subscript-store-ok", "x[*a] = 1\n"),
    ("starred-in-call-ok", "f(*a)\n"),
    ("starred-return-tuple-ok", "def f():\n    return *a, b\n"),
    ("starred-yield-ok", "def f():\n    yield *a, b\n"),
    ("starred-in-for-iter-ok", "for x in *a, b:\n    pass\n"),
    ("starred-in-comprehension-element-ok", "[*a for b in c]\n"),
    (
        "starred-varargs-annotation-ok",
        "def f(*args: *Ts):\n    pass\n",
    ),
    (
        "starred-in-match-subject-ok",
        "match *a, b:\n    case _:\n        pass\n",
    ),
    ("not-callable-genexp", "(x for x in y)()\n"),
    ("not-callable-lambda-ok", "(lambda: 0)()\n"),
    ("not-callable-bytes", "b'x'()\n"),
    ("not-callable-ellipsis", "...()\n"),
    ("not-subscriptable-none", "None[0]\n"),
    ("not-subscriptable-str-ok", "'abc'[0]\n"),
    ("not-subscriptable-ellipsis", "...[0]\n"),
    ("not-subscriptable-genexp", "(x for x in y)[0]\n"),
    ("not-subscriptable-store-ok", "None[0] = 1\n"),
    ("indices-bytes-str", "b'x'['a']\n"),
    ("indices-list-none", "[1]['a', 'b']\n"),
    ("indices-list-slice-ok", "[1][1:2]\n"),
    ("indices-list-bool-ok", "[1][True]\n"),
    ("indices-list-float", "[1][1.5]\n"),
    ("indices-listcomp-str", "[x for x in y]['a']\n"),
    ("indices-tuple-lambda", "(1, 2)[lambda: 0]\n"),
    ("indices-tuple-set", "(1, 2)[{1}]\n"),
    ("indices-tuple-fstring", "(1, 2)[f'x']\n"),
    ("indices-tuple-tstring", "(1, 2)[t'x']\n"),
    ("indices-tuple-none", "(1, 2)[None]\n"),
    ("is-literal-bytes", "x is b'a'\n"),
    ("is-literal-float", "x is 1.0\n"),
    ("is-literal-ellipsis-ok", "x is ...\n"),
    ("is-literal-true-ok", "x is True\n"),
    ("is-literal-empty-tuple", "x is ()\n"),
    ("is-literal-nonconst-tuple-ok", "x is (a, b)\n"),
    ("is-literal-list-ok", "x is []\n"),
    ("is-literal-fstring-ok", "x is f'a'\n"),
    ("is-literal-negative", "x is -1\n"),
    ("is-literal-both", "1 is 2\n"),
    ("is-literal-chain-second", "1 < x is 2\n"),
    ("is-literal-nested-tuple", "x is ((1,), 2)\n"),
    ("assert-empty-tuple-ok", "assert ()\n"),
    ("assert-tuple-with-message", "assert (x, y), 'm'\n"),
    (
        "finally-return-in-loop",
        "def f():\n    for x in y:\n        try:\n            pass\n        finally:\n            return\n",
    ),
    (
        "finally-break-in-if",
        "for x in y:\n    try:\n        pass\n    finally:\n        if x:\n            break\n",
    ),
    (
        "finally-break-in-except-in-finally",
        "for x in y:\n    try:\n        pass\n    finally:\n        try:\n            pass\n        except E:\n            break\n",
    ),
    (
        "finally-break-in-with",
        "for x in y:\n    try:\n        pass\n    finally:\n        with z:\n            break\n",
    ),
    (
        "finally-break-in-match",
        "for x in y:\n    try:\n        pass\n    finally:\n        match z:\n            case _:\n                break\n",
    ),
    (
        "finally-loop-else-break",
        "for x in y:\n    try:\n        pass\n    finally:\n        for z in w:\n            pass\n        else:\n            break\n",
    ),
    (
        "finally-twice-warns-once",
        "def f():\n    try:\n        return 1\n    finally:\n        x is 1\n",
    ),
];
