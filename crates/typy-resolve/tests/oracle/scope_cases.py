"""Sources whose symbol tables the resolver's oracle compares with CPython's, by name.

Each is a module CPython 3.15 compiles, and each reaches a rule of the symbol table that
CPython's `Lib` does not, or reaches rarely: annotation and type parameter scopes,
inlined comprehensions, implicit names, mangling, and the order of a table's children.

Run as a script, `scope_cases.py DIRECTORY` writes each case to `NAME.py` in DIRECTORY,
which `make fuzz` gives the fuzz target as inputs to start from.
"""

from __future__ import annotations

import pathlib
import sys

__all__ = ["CASES", "main"]

CASES: dict[str, str] = {
    'module-empty': '',
    'func-annotate-always': 'def f(): pass',
    'func-annotated': 'def f(a: A, *args: B, b: C = d, **kw: E) -> R: pass',
    'lambda': 'g = lambda a, b=d: a + c',
    'lambda-in-default': 'def f(a=lambda: x): pass',
    'module-annassign': (
        'x: int = 1\n'
        'y: str'
    ),
    'module-annassign-nonsimple': (
        '(x): int\n'
        'a.b: int\n'
        'c[0]: int = 1'
    ),
    'class-annassign': (
        'class C:\n'
        '    x: int\n'
        '    if c:\n'
        '        y: str'
    ),
    'class-annassign-unconditional': (
        'class C:\n'
        '    x: int'
    ),
    'func-annassign-unevaluated': (
        'def f():\n'
        '    x: Undefined\n'
        '    y: int = 1'
    ),
    'func-annassign-only-local': (
        'x = 1\n'
        'def f():\n'
        '    x: int\n'
        '    return x'
    ),
    'method-annotations': (
        'class C:\n'
        '    def m(self, a: T) -> R: pass'
    ),
    'future-annotations': (
        'from __future__ import annotations\n'
        'x: A\n'
        'class C:\n'
        '    y: B\n'
        '    def m(self, a: T) -> R: pass\n'
        'def f(b: U): pass'
    ),
    'listcomp-inlined-module': 'r = [x * k for x in xs if x]',
    'listcomp-inlined-function': (
        'def f(xs, k):\n'
        '    return [x * k for x in xs]'
    ),
    'setcomp-dictcomp-inlined': (
        'def f(xs):\n'
        '    a = {x for x in xs}\n'
        '    b = {k: v for k, v in xs}'
    ),
    'genexp-not-inlined': (
        'def f(xs, k):\n'
        '    return (x * k for x in xs)'
    ),
    'genexp-outermost-iter': (
        'def f():\n'
        '    return (x for x in a for y in b)'
    ),
    'nested-comps': (
        'def f(m):\n'
        '    return [[c for c in row] for row in m]'
    ),
    'genexp-in-listcomp-spliced': (
        'def f(m):\n'
        '    return [sum(c for c in row) for row in m]'
    ),
    'lambda-in-listcomp-spliced': (
        'def f(xs):\n'
        '    return [lambda: x for x in xs]'
    ),
    'listcomp-in-class': (
        'class C:\n'
        '    y = 1\n'
        '    z = [y for _ in range(3)]'
    ),
    'listcomp-in-class-annotation-not-inlined': (
        'class C:\n'
        '    x: [a for a in b]\n'
        '    def m(self) -> [c for c in d]: pass'
    ),
    'listcomp-in-module-annotation-inlined': 'x: [a for a in b]',
    'listcomp-in-typealias-in-class': (
        'class C:\n'
        '    type A = [a for a in b]'
    ),
    'listcomp-in-typealias-module': 'type A = [a for a in b]',
    'comp-iter-shadows-local': (
        'def f(y):\n'
        '    x = 1\n'
        '    return [x for x in y], x'
    ),
    'comp-cell': (
        'def f(y):\n'
        '    return [lambda: x for x in y]'
    ),
    'comp-cell-module': 'r = [lambda: x for x in y]',
    'type-alias': 'type A = list[int]',
    'type-alias-generic': 'type A[T] = list[T]',
    'type-alias-in-class': (
        'class C:\n'
        '    type A[T] = dict[T, B]'
    ),
    'generic-function': 'def f[T](x: T) -> T: return x',
    'generic-function-defaults': 'def f[T](a=1, *, b=2): pass',
    'generic-function-kwonly-no-default': 'def f[T](a, *, b): pass',
    'generic-function-decorator-default-outside': (
        '@d(T)\n'
        'def f[T](a=T): pass'
    ),
    'generic-class': 'class C[T](Base[T], metaclass=M): x: T',
    'generic-class-in-class': (
        'class O:\n'
        '    class C[T](B): pass'
    ),
    'generic-method': (
        'class C:\n'
        '    def m[T](self, x: T) -> T: return x'
    ),
    'typevar-bound-constraints-defaults': (
        'def f[T: int, U: (str, bytes), V = int, *Ts = Unpack[X], **P = [int]](): pass'
    ),
    'typevar-bound-and-default': 'class C[T: B = D]: pass',
    'typevar-bound-in-class': (
        'class O:\n'
        '    def f[T: B](self): pass'
    ),
    'typevar-bound-comprehension': 'def f[T: [a for a in b]](): pass',
    'lazy-import': (
        'lazy import a.b.c\n'
        'lazy from d import e as f\n'
        'import g.h as i'
    ),
    'global-in-function-marks-module': (
        'def f():\n'
        '    global x\n'
        '    x = 1'
    ),
    'global-at-module': (
        'global x\n'
        'x = 1'
    ),
    'global-then-nested-use': (
        'def f():\n'
        '    global x\n'
        '    x = 1\n'
        '    def g():\n'
        '        return x'
    ),
    'global-hides-outer-binding': (
        'def f():\n'
        '    x = 1\n'
        '    def g():\n'
        '        global x\n'
        '        def h():\n'
        '            return x'
    ),
    'nonlocal-cell-free': (
        'def f():\n'
        '    x = 1\n'
        '    def g():\n'
        '        nonlocal x\n'
        '        x = 2'
    ),
    'nonlocal-passes-through': (
        'def f():\n'
        '    x = 1\n'
        '    def g():\n'
        '        def h():\n'
        '            return x'
    ),
    'nonlocal-in-class': (
        'def f():\n'
        '    x = 1\n'
        '    class C:\n'
        '        nonlocal x\n'
        '        x = 2'
    ),
    'class-names-invisible-to-methods': (
        'class C:\n'
        '    x = 1\n'
        '    def m(self):\n'
        '        return x'
    ),
    'class-body-reads-function-local': (
        'def f():\n'
        '    x = 1\n'
        '    class C:\n'
        '        y = x'
    ),
    'class-body-rebinds-function-local': (
        'def f():\n'
        '    x = 1\n'
        '    class C:\n'
        '        x = x'
    ),
    'def-free-class': (
        'def f():\n'
        '    x = 1\n'
        '    class C:\n'
        '        x = 2\n'
        '        def m(self):\n'
        '            return x'
    ),
    'def-free-class-global-in-class': (
        'def f():\n'
        '    x = 1\n'
        '    class C:\n'
        '        global x\n'
        '        def m(self):\n'
        '            return x'
    ),
    'def-free-class-in-type-params': (
        'def outer():\n'
        '    x = 1\n'
        '    class C:\n'
        '        x = 2\n'
        '        class D[T](x):\n'
        '            def m(self):\n'
        '                return x'
    ),
    'annotation-sees-class-then-globals': (
        'def outer():\n'
        '    T = 1\n'
        '    U = 2\n'
        '    class C:\n'
        '        T = 3\n'
        '        def m(self, a: T, b: U): pass'
    ),
    'annotation-class-global': (
        'class C:\n'
        '    global T\n'
        '    def m(self, a: T): pass'
    ),
    'annotation-class-nonlocal': (
        'def outer():\n'
        '    T = 1\n'
        '    class C:\n'
        '        nonlocal T\n'
        '        T = 2\n'
        '        def m(self, a: T): pass'
    ),
    'augassign-no-use': (
        'def f():\n'
        '    x += 1'
    ),
    'del-is-local': (
        'def f():\n'
        '    del x'
    ),
    'except-name': (
        'def f():\n'
        '    try: pass\n'
        '    except E as e: pass'
    ),
    'for-target': (
        'def f():\n'
        '    for i, (j, *k) in z: pass'
    ),
    'with-target': (
        'def f():\n'
        '    with a as (b, c.d, e[0]): pass'
    ),
    'import-binding-names': (
        'def f():\n'
        '    import a.b.c\n'
        '    import d.e as g\n'
        '    from h import i, j as k\n'
        '    from . import l'
    ),
    'super-adds-class': (
        'class C:\n'
        '    def m(self):\n'
        '        return super().m()'
    ),
    'super-outside-class': (
        'def f():\n'
        '    return super'
    ),
    'super-at-module': 'x = super',
    'super-in-nested': (
        'class C:\n'
        '    def m(self):\n'
        '        def g():\n'
        '            return super()\n'
        '        return g'
    ),
    'super-store-not-use': (
        'class C:\n'
        '    def m(self):\n'
        '        super = 1'
    ),
    'dunder-class-explicit': (
        'class C:\n'
        '    def m(self):\n'
        '        return __class__'
    ),
    'dunder-class-bound-in-class': (
        'class C:\n'
        '    __class__ = 1\n'
        '    def m(self):\n'
        '        return __class__'
    ),
    'dunder-class-in-comprehension-in-class': (
        'class C:\n'
        '    r = [__class__ for _ in y]'
    ),
    'dunder-class-in-genexp-in-class': (
        'class C:\n'
        '    r = (__class__ for _ in y)'
    ),
    'super-in-method-annotation': (
        'class C:\n'
        '    def m(self) -> super: pass'
    ),
    'walrus-in-comp-function': (
        'def f(z):\n'
        '    return [y := x for x in z], y'
    ),
    'walrus-in-comp-module': 'r = [y := x for x in z]',
    'walrus-in-genexp-module': 'r = list(y := x for x in z)',
    'walrus-in-comp-global': (
        'def f(z):\n'
        '    global y\n'
        '    return [y := x for x in z]'
    ),
    'walrus-in-comp-in-lambda': 'g = lambda z: [y := x for x in z]',
    'walrus-plain': (
        'def f():\n'
        '    if (n := 10) > 5: return n'
    ),
    'debug-load': 'x = __debug__',
    'docstring-only': (
        "'doc'\n"
        'def f():\n'
        "    'doc'"
    ),
    'nested-flags': (
        'class C:\n'
        '    def m(self):\n'
        '        pass\n'
        '    class D:\n'
        '        def n(self): pass\n'
        'def f():\n'
        '    class E:\n'
        '        def o(self): pass'
    ),
    'function-named-top': (
        'def top():\n'
        '    x = 1\n'
        '    return x'
    ),
    'module-pass-through-free': (
        'def f():\n'
        '    a = b = c = 1\n'
        '    class C:\n'
        '        def m(self):\n'
        '            return a, b, c'
    ),
    'conditional-annotations-module': (
        'if c:\n'
        '    x: int\n'
        'y: str'
    ),
    'conditional-annotations-class-try': (
        'class C:\n'
        '    try:\n'
        '        x: int\n'
        '    except E:\n'
        '        pass'
    ),
    'conditional-annotations-class-in-function-comprehension': (
        'def f():\n'
        '    class C:\n'
        '        if c:\n'
        '            x: int\n'
        '        r = [y for y in z]'
    ),
    'async-comprehension-in-async-def': (
        'async def f(a):\n'
        '    return [x async for x in a]'
    ),
    'await-in-genexp': (
        'async def f(a):\n'
        '    return (await x for x in a)'
    ),
    'param-order': 'def f(a, /, b, *c, d, **e): pass',
    'mangling-in-class': (
        'class C:\n'
        '    __x = 1\n'
        '    def m(self, __y):\n'
        '        return self.__z, __w, __dunder__'
    ),
    'mangling-type-param': (
        'class C[__T]:\n'
        '    def m(self, a: __T, b: __U): pass'
    ),
    'mangling-generic-method': (
        'class C:\n'
        '    def m[__T](self, a: __T, b: __U): pass'
    ),
    'mangling-import': (
        'class C:\n'
        '    import __a.b\n'
        '    import __c'
    ),
    'duplicate-name-in-two-roles': (
        'def f(a):\n'
        '    a = 1\n'
        '    global_b = a'
    ),
    'global-and-use-in-different-children': (
        'def f():\n'
        '    def g():\n'
        '        global x\n'
        '    def h():\n'
        '        return x\n'
        '    x = 1'
    ),
    'unused-bound-cell-free-in-lambda-default': (
        'def f():\n'
        '    x = 1\n'
        '    return lambda y=x: y'
    ),
    'comprehension-target-attribute': (
        'def f(o):\n'
        '    return [1 for o.a in b]'
    ),
    'comp-iter-also-used-outside': (
        'def f(xs):\n'
        '    r = [x for x in xs]\n'
        '    return x'
    ),
    'class-in-comprehension': (
        'def f(xs):\n'
        "    return [type('C', (), {}) for x in xs]"
    ),
    'type-param-in-class-body-mangled-lookup': (
        'class C[T]:\n'
        '    def m(self) -> T: pass'
    ),
    'type-param-used-by-nested-class': (
        'def f[T]():\n'
        '    class C:\n'
        '        x: T\n'
        '        y = T'
    ),
    'comprehension-in-generic-class-bases': 'class C[T](*[b for b in bs]): pass',
    'walrus-in-comp-in-module-annotation': 'x: [y := 1 for _ in z]',
    'walrus-in-comp-in-function-annotation': 'def f(a: [y := 1 for _ in z]): pass',
    'class-annotation-block-position': (
        'class C:\n'
        '    def m(self): pass\n'
        '    x: int\n'
        '    def n(self): pass\n'
        '    y: str'
    ),
    'class-local-comprehension-reads-outer': (
        'def outer(k):\n'
        '    class C:\n'
        '        k = 1\n'
        '        values = [k for _ in ()]'
    ),
    'super-in-inlined-comp-in-method': (
        'class C:\n'
        '    def m(self):\n'
        '        return [super() for _ in y]'
    ),
    'super-in-lambda-in-class-body': (
        'class C:\n'
        '    f = lambda: super()'
    ),
    'user-classdict-in-method': (
        'class C:\n'
        '    def m(self):\n'
        '        return __classdict__'
    ),
    'user-classdict-in-comp-in-class': (
        'class C:\n'
        '    r = [__classdict__ for _ in y]'
    ),
    'user-cond-annotations-in-comp-in-class': (
        'class C:\n'
        '    r = [__conditional_annotations__ for _ in y]'
    ),
    'lambda-in-class-body-reads-class-name': (
        'class C:\n'
        '    x = 1\n'
        '    f = lambda: x'
    ),
    'type-alias-self-reference': 'type A = A | None',
    'generic-class-body-binds-type-param': (
        'class C[T]:\n'
        '    T = 1\n'
        '    def m(self): return T'
    ),
    'global-in-class-then-comprehension': (
        'class C:\n'
        '    global g\n'
        '    g = 1\n'
        '    r = [g for _ in y]'
    ),
    'annotation-in-conditional-function-class': (
        'def f():\n'
        '    if c:\n'
        '        class C:\n'
        '            x: int'
    ),
    'comprehension-walrus-nested-function-binds-innermost': (
        'def f():\n'
        '    x = 0\n'
        '    def g(y):\n'
        '        return [x := i for i in y]'
    ),
    'await-in-listcomp-in-async-def': (
        'async def f(a):\n'
        '    return [await x for x in a]'
    ),
    'async-genexp-outside-async': (
        'def f(a):\n'
        '    return (x async for x in a)'
    ),
    'class-scope-annotation-sees-global-decl-in-class': (
        'def f():\n'
        '    T = 1\n'
        '    class C:\n'
        '        global T\n'
        '        x: T'
    ),
    'typevar-bound-sees-class-names': (
        'def f():\n'
        '    B = 1\n'
        '    class C:\n'
        '        B = 2\n'
        '        def m[T: B](self): pass'
    ),
    'comprehension-iter-var-in-class-used-by-method': (
        'class C:\n'
        '    r = [x for x in y]\n'
        '    def m(self): return x'
    ),
    'unevaluated-annotation-comprehension-leaks': (
        'def f():\n'
        '    x: [y := 1 for _ in z]'
    ),
    'unevaluated-annotation-lambda-captures': (
        'def g():\n'
        '    q = 1\n'
        '    def f():\n'
        '        x: (lambda: q)'
    ),
    'unevaluated-annotation-plain-name-ignored': (
        'def g():\n'
        '    q = 1\n'
        '    def f():\n'
        '        x: q'
    ),
    'future-annotations-method-names-dropped': (
        'from __future__ import annotations\n'
        'def g():\n'
        '    q = 1\n'
        '    def f(a: q): pass'
    ),
    'class-comprehension-order-dependent': (
        'def f():\n'
        '    x = 1\n'
        '    class C:\n'
        '        def m(self, a: x): pass\n'
        '        r = [x for x in y]\n'
        '        def n(self, b: x): pass'
    ),
    'comprehension-unpacking-pep798': (
        'r = [*a for a in b]\n'
        's = {**d for d in e}'
    ),
    'order-assign-targets-before-value': 'x[(lambda p1: 1)()] = (lambda p2: 2)()',
    'order-dict-keys-before-values': (
        'd = {(lambda p1: 1)(): (lambda p2: 2)(), (lambda p3: 3)(): (lambda p4: 4)()}'
    ),
    'order-dictcomp-value-before-key': 'd = {(lambda pk: k)(): (lambda pv: v)() for k, v in y}',
    'order-ifexp-test-first': 'r = (lambda p1: 1) if (lambda p2: 2) else (lambda p3: 3)',
    'order-decorator-after-defaults': (
        '@(lambda f: f)\n'
        'def g(a=lambda p1: 1): pass'
    ),
    'order-annassign-annotation-before-value': (
        'x: (lambda p1: 1) = (lambda p2: 2)\n'
        'y: int = (lambda p3: 3)'
    ),
    'order-annotations-kwarg-before-kwonly': (
        'def f(*, a: (lambda p1: 1), **k: (lambda p2: 2)) -> (lambda p3: 3): pass'
    ),
    'order-walrus-value-before-target': (
        'def f():\n'
        '    (y := (lambda p1: 1))'
    ),
    'order-class-bases-keywords-before-body': (
        '@(lambda c: c)\n'
        'class C((lambda p1: 1)(), k=(lambda p2: 2)()):\n'
        '    f = lambda p3: 3'
    ),
    'order-generic-class': (
        'class C[T: (lambda p1: 1)](B[(lambda p2: 2)()]):\n'
        '    f = lambda p3: 3'
    ),
    'lineno-decorated-class': (
        '@dec\n'
        'class C:\n'
        '    pass'
    ),
    'lineno-multiline-annotation': (
        'x: (\n'
        '    int\n'
        ')'
    ),
    'lineno-multiline-def': (
        'def f(\n'
        '    a: int,\n'
        ') -> (\n'
        '    R): pass'
    ),
    'lineno-typevar-bound': (
        'def f[\n'
        '    T: (\n'
        '        int)\n'
        '](): pass'
    ),
    'lineno-genexp-lambda': (
        'r = list(\n'
        '    x for x in y), (\n'
        '    lambda: 1)'
    ),
    'err-annot-of-global-module': (
        'global x\n'
        'x: int'
    ),
    'walrus-in-lambda-in-comp-body-ok': 'r = [(lambda: (y := 1))() for x in z]',
    'err-lazy-in-annotation-block-ok': (
        'if c:\n'
        '    lazy import a'
    ),
}


def main() -> int:
    """Writes each case to a file of the directory named; returns the exit status."""
    directory = pathlib.Path(sys.argv[1])
    directory.mkdir(parents=True, exist_ok=True)
    for name, source in CASES.items():
        (directory / f"{name}.py").write_text(source, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
