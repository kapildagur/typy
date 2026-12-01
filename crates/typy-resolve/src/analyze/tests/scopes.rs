//! The scopes the second pass gives, one rule of CPython's analysis or a few in each
//! source: `global`, `nonlocal`, bindings, the class a block can see, free names, cells,
//! the names classes keep, type parameters, and comprehensions inlined or kept.

use super::{analysed_dump, differences};

/// Each source with the dump of CPython 3.15's tables of it.
const CASES: [(&str, &str, &str); 65] = [
    (
        "global-explicit",
        "def f():\n    global x\n    x = 1\n    return y\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' GLOBAL_EXPLICIT DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'x' GLOBAL_EXPLICIT DEF_GLOBAL|DEF_LOCAL\n    'y' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "global-module-declared",
        "global x\nx = 1\ndef f():\n    return x\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' GLOBAL_EXPLICIT DEF_GLOBAL|DEF_LOCAL\n  ANNOTATION '__annotate__' @3 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @3\n    'x' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "global-hides-binding-from-children",
        "def f():\n    global x\n    def g():\n        return x\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' GLOBAL_EXPLICIT DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' LOCAL DEF_LOCAL\n    'x' GLOBAL_EXPLICIT DEF_GLOBAL\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @3 nested\n      'x' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "binding-hides-global-from-children",
        "def f():\n    global x\n    def g():\n        x = 1\n        def h():\n            return x\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' GLOBAL_EXPLICIT DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' LOCAL DEF_LOCAL\n    'x' GLOBAL_EXPLICIT DEF_GLOBAL\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @3 nested\n      'h' LOCAL DEF_LOCAL\n      'x' CELL DEF_LOCAL\n      ANNOTATION '__annotate__' @5 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n      FUNCTION 'h' @5 nested\n        'x' FREE USE\n",
    ),
    (
        "nonlocal-free-and-cell",
        "def f():\n    x = 1\n    def g():\n        nonlocal x\n        x = 2\n    return g\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' LOCAL DEF_LOCAL|USE\n    'x' CELL DEF_LOCAL\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @3 nested\n      'x' FREE DEF_LOCAL|DEF_NONLOCAL\n",
    ),
    (
        "local-parameter-import",
        "def f(a, *b, **c):\n    import d\n    e = a\n    return b, c, d, e\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('a','b','c')\n    'a' LOCAL DEF_PARAM|USE\n    'b' LOCAL DEF_PARAM|USE\n    'c' LOCAL DEF_PARAM|USE\n    'd' LOCAL USE|DEF_IMPORT\n    'e' LOCAL DEF_LOCAL|USE\n",
    ),
    (
        "free-from-function",
        "def f():\n    x = 1\n    def g():\n        return x\n    return g\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' LOCAL DEF_LOCAL|USE\n    'x' CELL DEF_LOCAL\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @3 nested\n      'x' FREE USE\n",
    ),
    (
        "free-passed-through",
        "def f():\n    x = 1\n    def g():\n        def h():\n            return x\n        return h\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' LOCAL DEF_LOCAL\n    'x' CELL DEF_LOCAL\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @3 nested\n      'h' LOCAL DEF_LOCAL|USE\n      'x' FREE -\n      ANNOTATION '__annotate__' @4 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n      FUNCTION 'h' @4 nested\n        'x' FREE USE\n",
    ),
    (
        "free-through-lambda",
        "def f(x):\n    return lambda: lambda: x\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('x')\n    'x' CELL DEF_PARAM\n    FUNCTION '<lambda>' @2 nested\n      'x' FREE -\n      FUNCTION '<lambda>' @2 nested\n        'x' FREE USE\n",
    ),
    (
        "global-implicit",
        "x = 1\ndef f():\n    return x, len\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @2 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @2\n    'len' GLOBAL_IMPLICIT USE\n    'x' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "module-names",
        "import a\nb = 1\nprint(b)\n",
        "MODULE 'top' @0\n  'a' LOCAL DEF_IMPORT\n  'b' LOCAL DEF_LOCAL|USE\n  'print' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "class-locals-unseen-by-methods",
        "class C:\n    x = 1\n    def m(self):\n        return x\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'm' LOCAL DEF_LOCAL\n    'x' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @3 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n    FUNCTION 'm' @3 params('self')\n      'self' LOCAL DEF_PARAM\n      'x' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "class-in-function-free-class",
        "def f():\n    x = 1\n    class C:\n        x = 2\n        def m(self):\n            return x\n    return C\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL|USE\n    'x' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      'm' LOCAL DEF_LOCAL\n      'x' LOCAL DEF_LOCAL|DEF_FREE_CLASS\n      ANNOTATION '__annotate__' @5 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        '__classdict__' FREE USE\n      FUNCTION 'm' @5 nested params('self')\n        'self' LOCAL DEF_PARAM\n        'x' FREE USE\n",
    ),
    (
        "class-reads-function-local",
        "def f():\n    x = 1\n    class C:\n        y = x\n    return C\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL|USE\n    'x' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      'x' FREE USE\n      'y' LOCAL DEF_LOCAL\n",
    ),
    (
        "class-global-and-method",
        "def f():\n    x = 1\n    class C:\n        global x\n        def m(self):\n            return x\n    return C\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' GLOBAL_EXPLICIT DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL|USE\n    'x' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      'm' LOCAL DEF_LOCAL\n      'x' GLOBAL_EXPLICIT DEF_GLOBAL|DEF_FREE_CLASS\n      ANNOTATION '__annotate__' @5 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        '__classdict__' FREE USE\n      FUNCTION 'm' @5 nested params('self')\n        'self' LOCAL DEF_PARAM\n        'x' FREE USE\n",
    ),
    (
        "class-nonlocal",
        "def f():\n    x = 1\n    class C:\n        nonlocal x\n        x = 2\n    return C\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL|USE\n    'x' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      'x' FREE DEF_LOCAL|DEF_NONLOCAL\n",
    ),
    (
        "super-cell",
        "class C:\n    def m(self):\n        return super().m()\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'm' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n    FUNCTION 'm' @2 params('self')\n      '__class__' FREE USE\n      'self' LOCAL DEF_PARAM\n      'super' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "super-in-nested-function",
        "class C:\n    def m(self):\n        def n():\n            return super()\n        return n\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'm' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n    FUNCTION 'm' @2 params('self')\n      '__class__' FREE -\n      'n' LOCAL DEF_LOCAL|USE\n      'self' LOCAL DEF_PARAM\n      ANNOTATION '__annotate__' @3 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n      FUNCTION 'n' @3 nested\n        '__class__' FREE USE\n        'super' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "class-dunder-class-used",
        "class C:\n    def m(self):\n        return __class__\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'm' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n    FUNCTION 'm' @2 params('self')\n      '__class__' FREE USE\n      'self' LOCAL DEF_PARAM\n",
    ),
    (
        "annotation-sees-class",
        "class C:\n    x: int\n    T = int\n    def m(self, a: T) -> x: pass\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'T' LOCAL DEF_LOCAL\n    'int' GLOBAL_IMPLICIT USE\n    'm' LOCAL DEF_LOCAL\n    'x' LOCAL DEF_LOCAL|DEF_ANNOT\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n      'int' GLOBAL_IMPLICIT USE\n    ANNOTATION '__annotate__' @4 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      'T' GLOBAL_IMPLICIT USE\n      '__classdict__' FREE USE\n      'x' GLOBAL_IMPLICIT USE\n    FUNCTION 'm' @4 params('self','a')\n      'a' LOCAL DEF_PARAM\n      'self' LOCAL DEF_PARAM\n",
    ),
    (
        "annotation-class-global",
        "class C:\n    global T\n    def m(self, a: T): pass\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  'T' GLOBAL_EXPLICIT DEF_GLOBAL\n  CLASS 'C' @1\n    'T' GLOBAL_EXPLICIT DEF_GLOBAL\n    'm' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @3 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      'T' GLOBAL_EXPLICIT USE\n      '__classdict__' FREE USE\n    FUNCTION 'm' @3 params('self','a')\n      'a' LOCAL DEF_PARAM\n      'self' LOCAL DEF_PARAM\n",
    ),
    (
        "annotation-class-nonlocal",
        "def f():\n    T = 1\n    class C:\n        nonlocal T\n        def m(self, a: T): pass\n    return C\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL|USE\n    'T' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      'T' FREE DEF_NONLOCAL|DEF_FREE_CLASS\n      'm' LOCAL DEF_LOCAL\n      ANNOTATION '__annotate__' @5 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        'T' FREE USE\n        '__classdict__' FREE USE\n      FUNCTION 'm' @5 nested params('self','a')\n        'a' LOCAL DEF_PARAM\n        'self' LOCAL DEF_PARAM\n",
    ),
    (
        "annotation-class-nonlocal-assigned",
        "def f():\n    T = 1\n    class C:\n        nonlocal T\n        T = 2\n        def m(self, a: T): pass\n    return C\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL|USE\n    'T' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      'T' FREE DEF_LOCAL|DEF_NONLOCAL|DEF_FREE_CLASS\n      'm' LOCAL DEF_LOCAL\n      ANNOTATION '__annotate__' @6 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        'T' FREE USE\n        '__classdict__' FREE USE\n      FUNCTION 'm' @6 nested params('self','a')\n        'a' LOCAL DEF_PARAM\n        'self' LOCAL DEF_PARAM\n",
    ),
    (
        "global-hides-enclosing-binding",
        "def f():\n    x = 1\n    def g():\n        global x\n        def h():\n            return x\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' GLOBAL_EXPLICIT DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' LOCAL DEF_LOCAL\n    'x' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @3 nested\n      'h' LOCAL DEF_LOCAL\n      'x' GLOBAL_EXPLICIT DEF_GLOBAL\n      ANNOTATION '__annotate__' @5 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n      FUNCTION 'h' @5 nested\n        'x' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "nonlocal-of-rebound-type-param",
        "def f[T]():\n    def g():\n        T = 1\n        def h():\n            nonlocal T\n            T = 2\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  TYPE_PARAMETERS 'f' @1 params('.defaults')\n    '.defaults' LOCAL DEF_PARAM\n    'T' LOCAL DEF_LOCAL|DEF_TYPE_PARAM\n    ANNOTATION '__annotate__' @1 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'f' @1 nested\n      'g' LOCAL DEF_LOCAL\n      ANNOTATION '__annotate__' @2 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n      FUNCTION 'g' @2 nested\n        'T' CELL DEF_LOCAL\n        'h' LOCAL DEF_LOCAL\n        ANNOTATION '__annotate__' @4 nested params('.format')\n          '.format' LOCAL DEF_PARAM|USE\n        FUNCTION 'h' @4 nested\n          'T' FREE DEF_LOCAL|DEF_NONLOCAL\n",
    ),
    (
        "class-entry-passed-to-type-variable",
        "def f():\n    U = 1\n    class C:\n        U = int\n        def m[T: U](self): pass\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL\n    'U' LOCAL DEF_LOCAL\n    CLASS 'C' @3 nested\n      'U' LOCAL DEF_LOCAL\n      'int' GLOBAL_IMPLICIT USE\n      'm' LOCAL DEF_LOCAL\n      TYPE_PARAMETERS 'm' @5 nested params('.defaults')\n        '.defaults' LOCAL DEF_PARAM\n        'T' LOCAL DEF_LOCAL|DEF_TYPE_PARAM\n        '__classdict__' FREE USE|DEF_FREE_CLASS\n        TYPE_VARIABLE 'T' @5 nested params('.format')\n          '.format' LOCAL DEF_PARAM|USE\n          'U' GLOBAL_IMPLICIT USE\n          '__classdict__' FREE USE\n        ANNOTATION '__annotate__' @5 nested params('.format')\n          '.format' LOCAL DEF_PARAM|USE\n          '__classdict__' FREE USE\n        FUNCTION 'm' @5 nested params('self')\n          'self' LOCAL DEF_PARAM\n",
    ),
    (
        "annotation-function-local",
        "def f():\n    T = int\n    def g(a: T): pass\n    return g\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'T' CELL DEF_LOCAL\n    'g' LOCAL DEF_LOCAL|USE\n    'int' GLOBAL_IMPLICIT USE\n    ANNOTATION '__annotate__' @3 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      'T' FREE USE\n    FUNCTION 'g' @3 nested params('a')\n      'a' LOCAL DEF_PARAM\n",
    ),
    (
        "generic-function",
        "def f[T](a: T) -> T:\n    return a\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  TYPE_PARAMETERS 'f' @1 params('.defaults')\n    '.defaults' LOCAL DEF_PARAM\n    'T' CELL DEF_LOCAL|DEF_TYPE_PARAM\n    ANNOTATION '__annotate__' @1 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      'T' FREE USE\n    FUNCTION 'f' @1 nested params('a')\n      'a' LOCAL DEF_PARAM|USE\n",
    ),
    (
        "generic-class-in-class",
        "class O:\n    x = 1\n    class C[T: x](list[T]):\n        y = T\n",
        "MODULE 'top' @0\n  'O' LOCAL DEF_LOCAL\n  CLASS 'O' @1\n    'C' LOCAL DEF_LOCAL\n    'x' LOCAL DEF_LOCAL\n    TYPE_PARAMETERS 'C' @3\n      '.generic_base' LOCAL DEF_LOCAL|USE\n      '.type_params' CELL DEF_LOCAL|USE\n      'T' CELL DEF_LOCAL|USE|DEF_TYPE_PARAM\n      '__classdict__' FREE USE|DEF_FREE_CLASS\n      'list' GLOBAL_IMPLICIT USE\n      TYPE_VARIABLE 'T' @3 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        '__classdict__' FREE USE\n        'x' GLOBAL_IMPLICIT USE\n      CLASS 'C' @3 nested\n        '.type_params' FREE USE\n        'T' FREE USE\n        '__type_params__' LOCAL DEF_LOCAL\n        'y' LOCAL DEF_LOCAL\n",
    ),
    (
        "generic-method-sees-class",
        "class C:\n    U = int\n    def m[T: U](self, a: T) -> U:\n        return super()\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'U' LOCAL DEF_LOCAL\n    'int' GLOBAL_IMPLICIT USE\n    'm' LOCAL DEF_LOCAL\n    TYPE_PARAMETERS 'm' @3 params('.defaults')\n      '.defaults' LOCAL DEF_PARAM\n      'T' CELL DEF_LOCAL|DEF_TYPE_PARAM\n      '__class__' FREE -\n      '__classdict__' FREE USE|DEF_FREE_CLASS\n      TYPE_VARIABLE 'T' @3 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        'U' GLOBAL_IMPLICIT USE\n        '__classdict__' FREE USE\n      ANNOTATION '__annotate__' @3 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        'T' FREE USE\n        'U' GLOBAL_IMPLICIT USE\n        '__classdict__' FREE USE\n      FUNCTION 'm' @3 nested params('self','a')\n        '__class__' FREE USE\n        'a' LOCAL DEF_PARAM\n        'self' LOCAL DEF_PARAM\n        'super' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "type-alias-in-class",
        "class C:\n    T = int\n    type A[U] = dict[T, U]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'A' LOCAL DEF_LOCAL\n    'T' LOCAL DEF_LOCAL\n    'int' GLOBAL_IMPLICIT USE\n    TYPE_PARAMETERS 'A' @3\n      'U' CELL DEF_LOCAL|DEF_TYPE_PARAM\n      '__classdict__' FREE USE|DEF_FREE_CLASS\n      TYPE_ALIAS 'A' @3 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        'T' GLOBAL_IMPLICIT USE\n        'U' FREE USE\n        '__classdict__' FREE USE\n        'dict' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "type-param-shadowed",
        "def f[T]():\n    def g():\n        T = 1\n        def h():\n            return T\n    return T\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  TYPE_PARAMETERS 'f' @1 params('.defaults')\n    '.defaults' LOCAL DEF_PARAM\n    'T' CELL DEF_LOCAL|DEF_TYPE_PARAM\n    ANNOTATION '__annotate__' @1 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'f' @1 nested\n      'T' FREE USE\n      'g' LOCAL DEF_LOCAL\n      ANNOTATION '__annotate__' @2 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n      FUNCTION 'g' @2 nested\n        'T' CELL DEF_LOCAL\n        'h' LOCAL DEF_LOCAL\n        ANNOTATION '__annotate__' @4 nested params('.format')\n          '.format' LOCAL DEF_PARAM|USE\n        FUNCTION 'h' @4 nested\n          'T' FREE USE\n",
    ),
    (
        "type-param-free",
        "def f[T]():\n    def g():\n        return T\n    return g\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  TYPE_PARAMETERS 'f' @1 params('.defaults')\n    '.defaults' LOCAL DEF_PARAM\n    'T' CELL DEF_LOCAL|DEF_TYPE_PARAM\n    ANNOTATION '__annotate__' @1 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'f' @1 nested\n      'T' FREE -\n      'g' LOCAL DEF_LOCAL|USE\n      ANNOTATION '__annotate__' @2 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n      FUNCTION 'g' @2 nested\n        'T' FREE USE\n",
    ),
    (
        "conditional-annotations-class",
        "class C:\n    if c:\n        x: int\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    '__conditional_annotations__' GLOBAL_IMPLICIT USE\n    'c' GLOBAL_IMPLICIT USE\n    'x' LOCAL DEF_LOCAL|DEF_ANNOT\n    ANNOTATION '__annotate__' @3 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n      'int' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "conditional-annotations-module",
        "if c:\n    x: int\n",
        "MODULE 'top' @0\n  '__conditional_annotations__' GLOBAL_IMPLICIT USE\n  'c' GLOBAL_IMPLICIT USE\n  'x' LOCAL DEF_LOCAL|DEF_ANNOT\n  ANNOTATION '__annotate__' @2 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n    'int' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "listcomp-in-function",
        "def f(xs):\n    return [x + y for x in xs]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'xs' LOCAL DEF_PARAM|USE\n    'y' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "listcomp-at-module",
        "r = [x for x in y]\n",
        "MODULE 'top' @0\n  'r' LOCAL DEF_LOCAL\n  'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n  'y' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "listcomp-binds-parent-local",
        "def f(xs):\n    x = 0\n    return [x for x in xs], x\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'x' LOCAL DEF_LOCAL|USE\n    'xs' LOCAL DEF_PARAM|USE\n",
    ),
    (
        "listcomp-cell",
        "def f(xs):\n    return [lambda: x for x in xs]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'x' CELL DEF_LOCAL|DEF_COMP_ITER|DEF_COMP_CELL\n    'xs' LOCAL DEF_PARAM|USE\n    FUNCTION '<lambda>' @2 nested\n      'x' FREE USE\n",
    ),
    (
        "listcomp-cell-parent-local",
        "def f(xs):\n    x = 0\n    return [lambda: x for x in xs], x\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'x' CELL DEF_LOCAL|USE|DEF_COMP_CELL\n    'xs' LOCAL DEF_PARAM|USE\n    FUNCTION '<lambda>' @3 nested\n      'x' FREE USE\n",
    ),
    (
        "listcomp-reads-cell-of-parent",
        "def f(xs):\n    k = 1\n    g = lambda: k\n    return [k * x for x in xs]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'g' LOCAL DEF_LOCAL\n    'k' CELL DEF_LOCAL|USE\n    'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'xs' LOCAL DEF_PARAM|USE\n    FUNCTION '<lambda>' @3 nested\n      'k' FREE USE\n",
    ),
    (
        "listcomp-free-of-outer",
        "def f(k):\n    def g(xs):\n        return [k * x for x in xs]\n    return g\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('k')\n    'g' LOCAL DEF_LOCAL|USE\n    'k' CELL DEF_PARAM\n    ANNOTATION '__annotate__' @2 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @2 nested params('xs')\n      'k' FREE USE\n      'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n      'xs' LOCAL DEF_PARAM|USE\n",
    ),
    (
        "listcomp-free-used-by-parent",
        "def f(k):\n    def g(xs):\n        k\n        return [k for x in xs]\n    return g\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('k')\n    'g' LOCAL DEF_LOCAL|USE\n    'k' CELL DEF_PARAM\n    ANNOTATION '__annotate__' @2 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @2 nested params('xs')\n      'k' FREE USE\n      'x' LOCAL DEF_LOCAL|DEF_COMP_ITER\n      'xs' LOCAL DEF_PARAM|USE\n",
    ),
    (
        "listcomp-free-unused-by-parent",
        "def f(k):\n    def g(xs):\n        k = 2\n        return [k for x in xs]\n    return g\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('k')\n    'g' LOCAL DEF_LOCAL|USE\n    'k' LOCAL DEF_PARAM\n    ANNOTATION '__annotate__' @2 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @2 nested params('xs')\n      'k' LOCAL DEF_LOCAL|USE\n      'x' LOCAL DEF_LOCAL|DEF_COMP_ITER\n      'xs' LOCAL DEF_PARAM|USE\n",
    ),
    (
        "listcomp-lambda-reads-parent",
        "def f(xs):\n    k = 1\n    return [lambda: k for x in xs]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'k' CELL DEF_LOCAL\n    'x' LOCAL DEF_LOCAL|DEF_COMP_ITER\n    'xs' LOCAL DEF_PARAM|USE\n    FUNCTION '<lambda>' @3 nested\n      'k' FREE USE\n",
    ),
    (
        "listcomp-nested",
        "def f(xss):\n    return [[y for y in xs] for xs in xss]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xss')\n    'xs' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'xss' LOCAL DEF_PARAM|USE\n    'y' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "listcomp-nested-cell",
        "def f(xss):\n    return [[lambda: (x, y) for y in xs] for x in xss]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xss')\n    'x' CELL DEF_LOCAL|DEF_COMP_ITER|DEF_COMP_CELL\n    'xs' GLOBAL_IMPLICIT USE\n    'xss' LOCAL DEF_PARAM|USE\n    'y' CELL DEF_LOCAL|DEF_COMP_ITER|DEF_COMP_CELL\n    FUNCTION '<lambda>' @2 nested\n      'x' FREE USE\n      'y' FREE USE\n",
    ),
    (
        "listcomp-walrus",
        "def f(xs):\n    return [(last := x) for x in xs], last\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'last' LOCAL DEF_LOCAL|USE\n    'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'xs' LOCAL DEF_PARAM|USE\n",
    ),
    (
        "listcomp-walrus-module",
        "r = [(last := x) for x in y]\n",
        "MODULE 'top' @0\n  'last' GLOBAL_EXPLICIT DEF_GLOBAL\n  'r' LOCAL DEF_LOCAL\n  'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n  'y' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "listcomp-in-class",
        "class C:\n    xs = [1]\n    ys = [x for x in xs]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'xs' LOCAL DEF_LOCAL|USE\n    'ys' LOCAL DEF_LOCAL\n",
    ),
    (
        "listcomp-in-class-reads-class-local",
        "class C:\n    k = 1\n    ys = [k for x in y]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'k' LOCAL DEF_LOCAL\n    'x' LOCAL DEF_LOCAL|DEF_COMP_ITER\n    'y' GLOBAL_IMPLICIT USE\n    'ys' LOCAL DEF_LOCAL\n",
    ),
    (
        "listcomp-in-class-super",
        "class C:\n    def m(self):\n        pass\n    ys = [super() for x in y]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    '__class__' GLOBAL_IMPLICIT USE\n    'm' LOCAL DEF_LOCAL\n    'super' GLOBAL_IMPLICIT USE\n    'x' LOCAL DEF_LOCAL|DEF_COMP_ITER\n    'y' GLOBAL_IMPLICIT USE\n    'ys' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n    FUNCTION 'm' @2 params('self')\n      'self' LOCAL DEF_PARAM\n",
    ),
    (
        "listcomp-in-class-lambda-super",
        "class C:\n    ys = [lambda: super() for x in y]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    '__class__' GLOBAL_IMPLICIT -\n    'x' LOCAL DEF_LOCAL|DEF_COMP_ITER\n    'y' GLOBAL_IMPLICIT USE\n    'ys' LOCAL DEF_LOCAL\n    FUNCTION '<lambda>' @2 nested\n      '__class__' FREE USE\n      'super' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "listcomp-in-class-classdict",
        "class C:\n    ys = [x for x in y]\n    z: [a for a in b]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'y' GLOBAL_IMPLICIT USE\n    'ys' LOCAL DEF_LOCAL\n    'z' LOCAL DEF_LOCAL|DEF_ANNOT\n    ANNOTATION '__annotate__' @3 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n      'b' GLOBAL_IMPLICIT USE\n      FUNCTION '<listcomp>' @3 nested params('.0')\n        '.0' LOCAL DEF_PARAM\n        'a' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "listcomp-in-class-reads-function-local",
        "def f():\n    x = 1\n    class C:\n        y = [x for _ in z]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL\n    'x' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      '_' LOCAL DEF_LOCAL|DEF_COMP_ITER\n      'x' FREE USE|DEF_FREE_CLASS\n      'y' LOCAL DEF_LOCAL\n      'z' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "listcomp-in-class-reads-name-both-bind",
        "def f():\n    x = 1\n    class C:\n        x = 2\n        y = [x for _ in z]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'C' LOCAL DEF_LOCAL\n    'x' CELL DEF_LOCAL\n    CLASS 'C' @3 nested\n      '_' LOCAL DEF_LOCAL|DEF_COMP_ITER\n      'x' LOCAL DEF_LOCAL|DEF_FREE_CLASS\n      'y' LOCAL DEF_LOCAL\n      'z' GLOBAL_IMPLICIT USE\n",
    ),
    (
        "nested-listcomp-cell-of-name-outer-reads",
        "def f(xss):\n    x = 1\n    return [[lambda: x for x in ys] + [x] for ys in xss]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xss')\n    'x' CELL DEF_LOCAL|USE|DEF_COMP_CELL\n    'xss' LOCAL DEF_PARAM|USE\n    'ys' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    FUNCTION '<lambda>' @3 nested\n      'x' FREE USE\n",
    ),
    (
        "listcomp-in-method",
        "class C:\n    def m(self, xs):\n        return [super().f(x) for x in xs]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'm' LOCAL DEF_LOCAL\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n    FUNCTION 'm' @2 params('self','xs')\n      '__class__' FREE USE\n      'self' LOCAL DEF_PARAM\n      'super' GLOBAL_IMPLICIT USE\n      'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n      'xs' LOCAL DEF_PARAM|USE\n",
    ),
    (
        "set-and-dict-comprehensions",
        "def f(xs):\n    return {x for x in xs}, {x: y for x, y in xs}\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'xs' LOCAL DEF_PARAM|USE\n    'y' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "genexp-not-inlined",
        "def f(xs):\n    k = 1\n    return (k * x for x in xs)\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'k' CELL DEF_LOCAL\n    'xs' LOCAL DEF_PARAM|USE\n    FUNCTION '<genexpr>' @3 nested params('.0')\n      '.0' LOCAL DEF_PARAM\n      'k' FREE USE\n      'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "listcomp-in-annotation-in-class",
        "class C:\n    x: [a for a in b]\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'x' LOCAL DEF_LOCAL|DEF_ANNOT\n    ANNOTATION '__annotate__' @2 params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n      '__classdict__' FREE USE\n      'b' GLOBAL_IMPLICIT USE\n      FUNCTION '<listcomp>' @2 nested params('.0')\n        '.0' LOCAL DEF_PARAM\n        'a' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n",
    ),
    (
        "listcomp-in-type-param-in-class",
        "class C:\n    def m[T: [a for a in b]](self): pass\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'm' LOCAL DEF_LOCAL\n    TYPE_PARAMETERS 'm' @2 params('.defaults')\n      '.defaults' LOCAL DEF_PARAM\n      'T' LOCAL DEF_LOCAL|DEF_TYPE_PARAM\n      '__classdict__' FREE USE|DEF_FREE_CLASS\n      TYPE_VARIABLE 'T' @2 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        '__classdict__' FREE USE\n        'b' GLOBAL_IMPLICIT USE\n        FUNCTION '<listcomp>' @2 nested params('.0')\n          '.0' LOCAL DEF_PARAM\n          'a' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n      ANNOTATION '__annotate__' @2 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        '__classdict__' FREE USE\n      FUNCTION 'm' @2 nested params('self')\n        'self' LOCAL DEF_PARAM\n",
    ),
    (
        "comprehension-children-spliced",
        "def f(xs):\n    return [(lambda: x) for x in xs], [(lambda: y) for y in xs]\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1 params('xs')\n    'x' CELL DEF_LOCAL|DEF_COMP_ITER|DEF_COMP_CELL\n    'xs' LOCAL DEF_PARAM|USE\n    'y' CELL DEF_LOCAL|DEF_COMP_ITER|DEF_COMP_CELL\n    FUNCTION '<lambda>' @2 nested\n      'x' FREE USE\n    FUNCTION '<lambda>' @2 nested\n      'y' FREE USE\n",
    ),
    (
        "later-child-sees-inlined-name",
        "class C:\n    [x for x in y]\n    def m[T: x](self): pass\n",
        "MODULE 'top' @0\n  'C' LOCAL DEF_LOCAL\n  CLASS 'C' @1\n    'm' LOCAL DEF_LOCAL\n    'x' LOCAL DEF_LOCAL|USE|DEF_COMP_ITER\n    'y' GLOBAL_IMPLICIT USE\n    TYPE_PARAMETERS 'm' @3 params('.defaults')\n      '.defaults' LOCAL DEF_PARAM\n      'T' LOCAL DEF_LOCAL|DEF_TYPE_PARAM\n      '__classdict__' FREE USE|DEF_FREE_CLASS\n      TYPE_VARIABLE 'T' @3 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        '__classdict__' FREE USE\n        'x' GLOBAL_IMPLICIT USE\n      ANNOTATION '__annotate__' @3 nested params('.format')\n        '.format' LOCAL DEF_PARAM|USE\n        '__classdict__' FREE USE\n      FUNCTION 'm' @3 nested params('self')\n        'self' LOCAL DEF_PARAM\n",
    ),
    (
        "siblings-copy-their-sets",
        "def f():\n    def g():\n        global x\n    def h():\n        return x\n    x = 1\n",
        "MODULE 'top' @0\n  'f' LOCAL DEF_LOCAL\n  'x' GLOBAL_EXPLICIT DEF_GLOBAL\n  ANNOTATION '__annotate__' @1 params('.format')\n    '.format' LOCAL DEF_PARAM|USE\n  FUNCTION 'f' @1\n    'g' LOCAL DEF_LOCAL\n    'h' LOCAL DEF_LOCAL\n    'x' CELL DEF_LOCAL\n    ANNOTATION '__annotate__' @2 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'g' @2 nested\n      'x' GLOBAL_EXPLICIT DEF_GLOBAL\n    ANNOTATION '__annotate__' @4 nested params('.format')\n      '.format' LOCAL DEF_PARAM|USE\n    FUNCTION 'h' @4 nested\n      'x' FREE USE\n",
    ),
];

#[test]
fn each_source_gets_the_tables_cpython_gives_it() {
    let found = differences(
        CASES
            .iter()
            .map(|&(name, source, expected)| (name, expected.to_owned(), analysed_dump(source))),
    );
    assert!(
        found.is_empty(),
        "{} of {} differ:\n{}",
        found.len(),
        CASES.len(),
        found.join("\n")
    );
}
