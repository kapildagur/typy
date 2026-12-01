//! The first pass over sources that reach each statement, expression, annotation and type
//! parameter scope: the blocks and flags it records are CPython's, from CPython 3.15's own
//! dumps without what its second pass adds.

use super::first_pass;

/// Each source with CPython's first pass of it: the dump of its tables without scopes,
/// without the names a block only passes through, and without `DEF_FREE_CLASS` and
/// `DEF_COMP_CELL`, which the second pass adds.
const CASES: [(&str, &str, &str); 44] = [
    (
        "names-assign-delete",
        "x = y + z\ndel w\nx.a = v\nx[i] = u\n",
        "MODULE 'top' @0\n  'i' USE\n  'u' USE\n  'v' USE\n  'w' DEF_LOCAL\n  'x' DEF_LOCAL|USE\n  'y' USE\n  'z' USE\n",
    ),
    (
        "augmented-assignment",
        "x += 1\ndef f():\n    y += 1\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  'x' DEF_LOCAL\n  ANNOTATION '__annotate__' @2 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @2\n    'y' DEF_LOCAL\n",
    ),
    (
        "imports",
        "import a.b.c\nimport d as e\nfrom f import g, h as i\nfrom . import j\nfrom k import *\nimport l.m as n\n",
        "MODULE 'top' @0\n  'a' DEF_IMPORT\n  'e' DEF_IMPORT\n  'g' DEF_IMPORT\n  'i' DEF_IMPORT\n  'j' DEF_IMPORT\n  'n' DEF_IMPORT\n",
    ),
    (
        "lazy-imports",
        "lazy import a\nlazy from b import c\n",
        "MODULE 'top' @0\n  'a' DEF_IMPORT\n  'c' DEF_IMPORT\n",
    ),
    (
        "module-global",
        "global x\nx = 1\n",
        "MODULE 'top' @0\n  'x' DEF_GLOBAL|DEF_LOCAL\n",
    ),
    (
        "function-parameters",
        "@dec\ndef f(a, /, b, *c, d=one, e, **g):\n    return a\n",
        "MODULE 'top' @0\n  'dec' USE\n  'f' DEF_LOCAL\n  'one' USE\n  ANNOTATION '__annotate__' @2 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @2 params('a','b','d','e','c','g')\n    'a' DEF_PARAM|USE\n    'b' DEF_PARAM\n    'c' DEF_PARAM\n    'd' DEF_PARAM\n    'e' DEF_PARAM\n    'g' DEF_PARAM\n",
    ),
    (
        "nested-nonlocal-global",
        "def f():\n    x = 1\n    def g():\n        nonlocal x\n        global y\n        y = x\n    return g\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  'y' DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' DEF_LOCAL|USE\n    'x' DEF_LOCAL\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' DEF_PARAM|USE\n    FUNCTION 'g' @3 nested\n      'x' DEF_NONLOCAL|USE\n      'y' DEF_GLOBAL|DEF_LOCAL\n",
    ),
    (
        "class-methods-super",
        "class C(B, metaclass=M):\n    attr = 1\n    def m(self):\n        return super().m()\n    def n(self):\n        return attr\n",
        "MODULE 'top' @0\n  'B' USE\n  'C' DEF_LOCAL\n  'M' USE\n  CLASS 'C' @1\n    'attr' DEF_LOCAL\n    'm' DEF_LOCAL\n    'n' DEF_LOCAL\n    ANNOTATION '__annotate__' @3 params('.format')\n      '.format' DEF_PARAM|USE\n      '__classdict__' USE\n    FUNCTION 'm' @3 params('self')\n      '__class__' USE\n      'self' DEF_PARAM\n      'super' USE\n    ANNOTATION '__annotate__' @5 params('.format')\n      '.format' DEF_PARAM|USE\n      '__classdict__' USE\n    FUNCTION 'n' @5 params('self')\n      'attr' USE\n      'self' DEF_PARAM\n",
    ),
    (
        "lambda",
        "f = lambda a, b=x, *c, d=y, **e: a + b + c\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  'x' USE\n  'y' USE\n  FUNCTION '<lambda>' @1 params('a','b','d','c','e')\n    'a' DEF_PARAM|USE\n    'b' DEF_PARAM|USE\n    'c' DEF_PARAM|USE\n    'd' DEF_PARAM\n    'e' DEF_PARAM\n",
    ),
    (
        "lambda-in-default-and-decorator",
        "@(lambda f: f)\ndef g(a=lambda p: p): pass\n",
        "MODULE 'top' @0\n  'g' DEF_LOCAL\n  FUNCTION '<lambda>' @2 params('p')\n    'p' DEF_PARAM|USE\n  FUNCTION '<lambda>' @1 params('f')\n    'f' DEF_PARAM|USE\n  ANNOTATION '__annotate__' @2 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'g' @2 params('a')\n    'a' DEF_PARAM\n",
    ),
    (
        "control-flow",
        "if a:\n    b = 1\nelif c:\n    pass\nelse:\n    d = 2\nwhile e:\n    break\nelse:\n    continue_ = 3\nfor f in g:\n    h = f\nelse:\n    i = 4\n",
        "MODULE 'top' @0\n  'a' USE\n  'b' DEF_LOCAL\n  'c' USE\n  'continue_' DEF_LOCAL\n  'd' DEF_LOCAL\n  'e' USE\n  'f' DEF_LOCAL|USE\n  'g' USE\n  'h' DEF_LOCAL\n  'i' DEF_LOCAL\n",
    ),
    (
        "with-try-raise-assert",
        "with a as b, c as (d, e):\n    pass\ntry:\n    f()\nexcept E as g:\n    raise X from g\nexcept (F, G):\n    pass\nelse:\n    h = 1\nfinally:\n    i = 2\nassert j, k\n",
        "MODULE 'top' @0\n  'E' USE\n  'F' USE\n  'G' USE\n  'X' USE\n  'a' USE\n  'b' DEF_LOCAL\n  'c' USE\n  'd' DEF_LOCAL\n  'e' DEF_LOCAL\n  'f' USE\n  'g' DEF_LOCAL|USE\n  'h' DEF_LOCAL\n  'i' DEF_LOCAL\n  'j' USE\n  'k' USE\n",
    ),
    (
        "try-star",
        "try:\n    a()\nexcept* E as b:\n    c = b\n",
        "MODULE 'top' @0\n  'E' USE\n  'a' USE\n  'b' DEF_LOCAL|USE\n  'c' DEF_LOCAL\n",
    ),
    (
        "async",
        "async def f(x):\n    await x\n    async for a in b:\n        pass\n    async with c as d:\n        pass\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1 params('x')\n    'a' DEF_LOCAL\n    'b' USE\n    'c' USE\n    'd' DEF_LOCAL\n    'x' DEF_PARAM|USE\n",
    ),
    (
        "generators",
        "def f():\n    yield a\n    yield\n    x = yield from b\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'a' USE\n    'b' USE\n    'x' DEF_LOCAL\n",
    ),
    (
        "strings",
        "s = f'{a!r:>{b}} {c=}'\nt = t'{d} {e:{f}}'\n",
        "MODULE 'top' @0\n  'a' USE\n  'b' USE\n  'c' USE\n  'd' USE\n  'e' USE\n  'f' USE\n  's' DEF_LOCAL\n  't' DEF_LOCAL\n",
    ),
    (
        "operators",
        "r = (a if b else c, not d, -e, f and g or h, i < j <= k, l[m:n:o], {p: q, **s}, {u}, [v, *w], x.y)\n",
        "MODULE 'top' @0\n  'a' USE\n  'b' USE\n  'c' USE\n  'd' USE\n  'e' USE\n  'f' USE\n  'g' USE\n  'h' USE\n  'i' USE\n  'j' USE\n  'k' USE\n  'l' USE\n  'm' USE\n  'n' USE\n  'o' USE\n  'p' USE\n  'q' USE\n  'r' DEF_LOCAL\n  's' USE\n  'u' USE\n  'v' USE\n  'w' USE\n  'x' USE\n",
    ),
    (
        "walrus",
        "if (a := 1):\n    pass\ndef f():\n    if (b := 2):\n        return b\n",
        "MODULE 'top' @0\n  'a' DEF_LOCAL\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @3 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @3\n    'b' DEF_LOCAL|USE\n",
    ),
    (
        "match",
        "match subject:\n    case 1 | 2:\n        pass\n    case [a, *rest]:\n        pass\n    case {'k': v, **others}:\n        pass\n    case Point(x, y=yy) as p:\n        pass\n    case Value.const:\n        pass\n    case None:\n        pass\n    case _:\n        pass\n",
        "MODULE 'top' @0\n  'Point' USE\n  'Value' USE\n  'a' DEF_LOCAL\n  'others' DEF_LOCAL\n  'p' DEF_LOCAL\n  'rest' DEF_LOCAL\n  'subject' USE\n  'v' DEF_LOCAL\n  'x' DEF_LOCAL\n  'yy' DEF_LOCAL\n",
    ),
    (
        "type-alias",
        "type A = list[B]\nclass C:\n    type D = dict[E, F]\n",
        "MODULE 'top' @0\n  'A' DEF_LOCAL\n  'C' DEF_LOCAL\n  TYPE_ALIAS 'A' @1 params('.format')\n    '.format' DEF_PARAM|USE\n    'B' USE\n    'list' USE\n  CLASS 'C' @2\n    'D' DEF_LOCAL\n    TYPE_ALIAS 'D' @3 params('.format')\n      '.format' DEF_PARAM|USE\n      'E' USE\n      'F' USE\n      '__classdict__' USE\n      'dict' USE\n",
    ),
    (
        "mangling",
        "class C:\n    __x = 1\n    import __m\n    def __f(self, __a, *, __k):\n        global __g\n        return self.__y, __a\n    class __D:\n        __z = 1\n",
        "MODULE 'top' @0\n  'C' DEF_LOCAL\n  '_C__g' DEF_GLOBAL\n  CLASS 'C' @1\n    '_C__D' DEF_LOCAL\n    '_C__f' DEF_LOCAL\n    '_C__m' DEF_IMPORT\n    '_C__x' DEF_LOCAL\n    ANNOTATION '__annotate__' @4 params('.format')\n      '.format' DEF_PARAM|USE\n      '__classdict__' USE\n    FUNCTION '__f' @4 params('self','_C__a','_C__k')\n      '_C__a' DEF_PARAM|USE\n      '_C__g' DEF_GLOBAL\n      '_C__k' DEF_PARAM\n      'self' DEF_PARAM|USE\n    CLASS '__D' @7\n      '_D__z' DEF_LOCAL\n",
    ),
    (
        "debug-load",
        "print(__debug__)\ndef f():\n    return __debug__\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  'print' USE\n  ANNOTATION '__annotate__' @2 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @2\n",
    ),
    (
        "generator-expression",
        "def f(xs, k):\n    return (x * k for x in xs if x for y in x)\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs','k')\n    'k' DEF_PARAM\n    'xs' DEF_PARAM|USE\n    FUNCTION '<genexpr>' @2 nested params('.0')\n      '.0' DEF_PARAM\n      'k' USE\n      'x' DEF_LOCAL|USE|DEF_COMP_ITER\n      'y' DEF_LOCAL|DEF_COMP_ITER\n",
    ),
    (
        "generator-expression-module",
        "g = (a for a in b)\n",
        "MODULE 'top' @0\n  'b' USE\n  'g' DEF_LOCAL\n  FUNCTION '<genexpr>' @1 params('.0')\n    '.0' DEF_PARAM\n    'a' DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "async-generator-expression",
        "async def f(xs):\n    return (await x async for x in xs)\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'xs' DEF_PARAM|USE\n    FUNCTION '<genexpr>' @2 nested params('.0')\n      '.0' DEF_PARAM\n      'x' DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "module-annotations",
        "x: int = 1\ny: str\n(z): int\na.b: int\nc[0]: int = 2\n",
        "MODULE 'top' @0\n  '__conditional_annotations__' USE\n  'a' USE\n  'c' USE\n  'x' DEF_LOCAL|DEF_ANNOT\n  'y' DEF_LOCAL|DEF_ANNOT\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n    'int' USE\n    'str' USE\n",
    ),
    (
        "class-annotations",
        "class C:\n    x: int\n    if c:\n        y: str\n    def m(self, a: T) -> R: pass\n",
        "MODULE 'top' @0\n  'C' DEF_LOCAL\n  CLASS 'C' @1\n    '__conditional_annotations__' USE\n    'c' USE\n    'm' DEF_LOCAL\n    'x' DEF_LOCAL|DEF_ANNOT\n    'y' DEF_LOCAL|DEF_ANNOT\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' DEF_PARAM|USE\n      '__classdict__' USE\n      'int' USE\n      'str' USE\n    ANNOTATION '__annotate__' @5 params('.format')\n      '.format' DEF_PARAM|USE\n      'R' USE\n      'T' USE\n      '__classdict__' USE\n    FUNCTION 'm' @5 params('self','a')\n      'a' DEF_PARAM\n      'self' DEF_PARAM\n",
    ),
    (
        "function-annotations-unevaluated",
        "def f():\n    x: Undefined\n    y: int = 1\n    z: (lambda: w) = 2\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'x' DEF_LOCAL|DEF_ANNOT\n    'y' DEF_LOCAL|DEF_ANNOT\n    'z' DEF_LOCAL|DEF_ANNOT\n    ANNOTATION '__annotate__' @2 nested params('.format')\n      '.format' DEF_PARAM|USE\n      FUNCTION '<lambda>' @4 nested\n        'w' USE\n",
    ),
    (
        "future-annotations",
        "from __future__ import annotations\nx: A\nclass C:\n    y: B\n    def m(self, a: T) -> R: pass\ndef f(b: U): pass\n",
        "MODULE 'top' @0\n  'C' DEF_LOCAL\n  '__conditional_annotations__' USE\n  'annotations' DEF_IMPORT\n  'f' DEF_LOCAL\n  'x' DEF_LOCAL|DEF_ANNOT\n  CLASS 'C' @3\n    'm' DEF_LOCAL\n    'y' DEF_LOCAL|DEF_ANNOT\n    FUNCTION 'm' @5 params('self','a')\n      'a' DEF_PARAM\n      'self' DEF_PARAM\n  FUNCTION 'f' @6 params('b')\n    'b' DEF_PARAM\n",
    ),
    (
        "generic-function",
        "def f[T, *Ts, **P](x: T) -> T:\n    return x\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  TYPE_PARAMETERS 'f' @1 params('.defaults')\n    '.defaults' DEF_PARAM\n    'P' DEF_LOCAL|DEF_TYPE_PARAM\n    'T' DEF_LOCAL|DEF_TYPE_PARAM\n    'Ts' DEF_LOCAL|DEF_TYPE_PARAM\n    ANNOTATION '__annotate__' @1 nested params('.format')\n      '.format' DEF_PARAM|USE\n      'T' USE\n    FUNCTION 'f' @1 nested params('x')\n      'x' DEF_PARAM|USE\n",
    ),
    (
        "generic-function-defaults",
        "@d(T)\ndef f[T](a=T, *, b=2): pass\n",
        "MODULE 'top' @0\n  'T' USE\n  'd' USE\n  'f' DEF_LOCAL\n  TYPE_PARAMETERS 'f' @2 params('.defaults','.kwdefaults')\n    '.defaults' DEF_PARAM\n    '.kwdefaults' DEF_PARAM\n    'T' DEF_LOCAL|DEF_TYPE_PARAM\n    ANNOTATION '__annotate__' @2 nested params('.format')\n      '.format' DEF_PARAM|USE\n    FUNCTION 'f' @2 nested params('a','b')\n      'a' DEF_PARAM\n      'b' DEF_PARAM\n",
    ),
    (
        "generic-class",
        "class C[T: int, U: (str, bytes) = str](Base[T], metaclass=M):\n    x: T\n",
        "MODULE 'top' @0\n  'C' DEF_LOCAL\n  TYPE_PARAMETERS 'C' @1\n    '.generic_base' DEF_LOCAL|USE\n    '.type_params' DEF_LOCAL|USE\n    'Base' USE\n    'M' USE\n    'T' DEF_LOCAL|USE|DEF_TYPE_PARAM\n    'U' DEF_LOCAL|DEF_TYPE_PARAM\n    TYPE_VARIABLE 'T' @1 nested params('.format')\n      '.format' DEF_PARAM|USE\n      'int' USE\n    TYPE_VARIABLE 'U' @1 nested params('.format')\n      '.format' DEF_PARAM|USE\n      'bytes' USE\n      'str' USE\n    TYPE_VARIABLE 'U' @1 nested params('.format')\n      '.format' DEF_PARAM|USE\n      'str' USE\n    CLASS 'C' @1 nested\n      '.type_params' USE\n      '__type_params__' DEF_LOCAL\n      'x' DEF_LOCAL|DEF_ANNOT\n      ANNOTATION '__annotate__' @2 nested params('.format')\n        '.format' DEF_PARAM|USE\n        'T' USE\n        '__classdict__' USE\n",
    ),
    (
        "generic-in-class",
        "class O:\n    def m[T](self, a: T) -> T: pass\n    class C[U](B): pass\n    type A[V = int] = list[V]\n",
        "MODULE 'top' @0\n  'O' DEF_LOCAL\n  CLASS 'O' @1\n    'A' DEF_LOCAL\n    'C' DEF_LOCAL\n    'm' DEF_LOCAL\n    TYPE_PARAMETERS 'm' @2 params('.defaults')\n      '.defaults' DEF_PARAM\n      'T' DEF_LOCAL|DEF_TYPE_PARAM\n      '__classdict__' USE\n      ANNOTATION '__annotate__' @2 nested params('.format')\n        '.format' DEF_PARAM|USE\n        'T' USE\n        '__classdict__' USE\n      FUNCTION 'm' @2 nested params('self','a')\n        'a' DEF_PARAM\n        'self' DEF_PARAM\n    TYPE_PARAMETERS 'C' @3\n      '.generic_base' DEF_LOCAL|USE\n      '.type_params' DEF_LOCAL|USE\n      'B' USE\n      'U' DEF_LOCAL|DEF_TYPE_PARAM\n      '__classdict__' USE\n      CLASS 'C' @3 nested\n        '.type_params' USE\n        '__type_params__' DEF_LOCAL\n    TYPE_PARAMETERS 'A' @4\n      'V' DEF_LOCAL|DEF_TYPE_PARAM\n      '__classdict__' USE\n      TYPE_VARIABLE 'V' @4 nested params('.format')\n        '.format' DEF_PARAM|USE\n        '__classdict__' USE\n        'int' USE\n      TYPE_ALIAS 'A' @4 nested params('.format')\n        '.format' DEF_PARAM|USE\n        'V' USE\n        '__classdict__' USE\n        'list' USE\n",
    ),
    (
        "generic-class-mangling",
        "class C[__T](__Base):\n    def f[__U](self, a: __T, b: __U) -> __V: pass\n",
        "MODULE 'top' @0\n  'C' DEF_LOCAL\n  TYPE_PARAMETERS 'C' @1\n    '.generic_base' DEF_LOCAL|USE\n    '.type_params' DEF_LOCAL|USE\n    '_C__T' DEF_LOCAL|DEF_TYPE_PARAM\n    '__Base' USE\n    CLASS 'C' @1 nested\n      '.type_params' USE\n      '__type_params__' DEF_LOCAL\n      'f' DEF_LOCAL\n      TYPE_PARAMETERS 'f' @2 nested params('.defaults')\n        '.defaults' DEF_PARAM\n        '_C__U' DEF_LOCAL|DEF_TYPE_PARAM\n        '__classdict__' USE\n        ANNOTATION '__annotate__' @2 nested params('.format')\n          '.format' DEF_PARAM|USE\n          '_C__T' USE\n          '_C__U' USE\n          '_C__V' USE\n          '__classdict__' USE\n        FUNCTION 'f' @2 nested params('self','a','b')\n          'a' DEF_PARAM\n          'b' DEF_PARAM\n          'self' DEF_PARAM\n",
    ),
    (
        "super-outside-class",
        "def f():\n    return super()\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1\n    '__class__' USE\n    'super' USE\n",
    ),
    (
        "conditional-annotations-module",
        "if a:\n    x: int\n",
        "MODULE 'top' @0\n  '__conditional_annotations__' USE\n  'a' USE\n  'x' DEF_LOCAL|DEF_ANNOT\n  ANNOTATION '__annotate__' @2 params('.format')\n    '.format' DEF_PARAM|USE\n    'int' USE\n",
    ),
    (
        "calls-keywords",
        "f(a, b=c, **d)\nclass C(B, k=v, **kw): pass\n",
        "MODULE 'top' @0\n  'B' USE\n  'C' DEF_LOCAL\n  'a' USE\n  'c' USE\n  'd' USE\n  'f' USE\n  'kw' USE\n  'v' USE\n  CLASS 'C' @2\n",
    ),
    (
        "bare-raise",
        "def f():\n    try:\n        pass\n    except E:\n        raise\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'E' USE\n",
    ),
    (
        "await-in-generator-expression",
        "async def f(xs):\n    return (await x for x in xs)\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'xs' DEF_PARAM|USE\n    FUNCTION '<genexpr>' @2 nested params('.0')\n      '.0' DEF_PARAM\n      'x' DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "walrus-generator-function",
        "def f():\n    return ((y := x) for x in z)\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'y' DEF_LOCAL\n    'z' USE\n    FUNCTION '<genexpr>' @2 nested params('.0')\n      '.0' DEF_PARAM\n      'x' DEF_LOCAL|USE|DEF_COMP_ITER\n      'y' DEF_LOCAL|DEF_NONLOCAL\n",
    ),
    (
        "walrus-generator-global",
        "def f():\n    global y\n    return ((y := x) for x in z)\n",
        "MODULE 'top' @0\n  'f' DEF_LOCAL\n  'y' DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'y' DEF_GLOBAL|DEF_LOCAL\n    'z' USE\n    FUNCTION '<genexpr>' @3 nested params('.0')\n      '.0' DEF_PARAM\n      'x' DEF_LOCAL|USE|DEF_COMP_ITER\n      'y' DEF_GLOBAL|DEF_LOCAL\n",
    ),
    (
        "walrus-generator-module",
        "g = ((y := x) for x in z)\n",
        "MODULE 'top' @0\n  'g' DEF_LOCAL\n  'y' DEF_GLOBAL\n  'z' USE\n  FUNCTION '<genexpr>' @1 params('.0')\n    '.0' DEF_PARAM\n    'x' DEF_LOCAL|USE|DEF_COMP_ITER\n    'y' DEF_GLOBAL|DEF_LOCAL\n",
    ),
    (
        "walrus-passes-annotation",
        "x: ((y := a) for a in b)\n",
        "MODULE 'top' @0\n  '__conditional_annotations__' USE\n  'x' DEF_LOCAL|DEF_ANNOT\n  'y' DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n    'b' USE\n    FUNCTION '<genexpr>' @1 nested params('.0')\n      '.0' DEF_PARAM\n      'a' DEF_LOCAL|USE|DEF_COMP_ITER\n      'y' DEF_GLOBAL|DEF_LOCAL\n",
    ),
    (
        "annotated-not-simple-with-value",
        "(w): int = 3\n",
        "MODULE 'top' @0\n  '__conditional_annotations__' USE\n  'w' DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' DEF_PARAM|USE\n    'int' USE\n",
    ),
];

#[test]
fn each_source_records_the_blocks_and_flags_cpython_s_first_pass_records() {
    let mut differences = Vec::new();
    for (name, source, expected) in CASES {
        let actual = first_pass(source).unwrap_or_else(|error| format!("error: {error}"));
        if actual != expected {
            differences.push(format!(
                "{name}:\n--- CPython\n{expected}--- resolver\n{actual}"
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
