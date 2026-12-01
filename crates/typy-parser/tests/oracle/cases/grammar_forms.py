# One form of each alternative of the grammar's rules that the standard library seldom writes.
x: int
(x): int = 1
a.b: int
a[0]: int = 1
a = b = c = d
a.b.c = a[b][c] = a().b = a(b)[c] = (a).b = 1
*a, b = [c, *d] = (e, *f) = g
a += 1; a -= 1; a *= 1; a @= 1; a /= 1; a %= 1; a &= 1
a |= 1; a ^= 1; a <<= 1; a >>= 1; a **= 1; a //= 1
x = *a, *b
x = yield_ = lambda: (yield)
del a, (b, c), [d], e.f, g[0], (h), (i.j), [k,], ()
assert a
assert a, b
import a.b.c as d, e
lazy import a.b as c
lazy import d
from . import a
from .. import (a, b,)
from ...a import *
from .... import b
lazy from a import b
lazy from .a import (b as c)
lazy = type = match = case = _ = 1
lazy.x, type.x, match[1], case(1), _.x


@a.b(c)
@d
@(e := f)
@g[0]
def f[T, *Ts, **P](a, /, b: int = 1, *c: *Ts, d, e=2, **f: int) -> T:
    global g, h
    def inner():
        nonlocal a
        return
    return a, *b
    raise
    raise a
    raise a from b


@decorator
async def f[T: int = str, U: (int, str) = int, *Ts = *tuple[int], **P = [int, str]]():
    await a ** b
    x = yield
    x = yield a, b
    x = yield from a
    async for a, *b in c:
        pass
    else:
        pass
    async with a as (b, c), d as e.f:
        pass
    async with (a as b, c as d,):
        pass
    return [a async for a in b if c if d for e in f]


@decorator
class A[T: (int, str), *Ts, **P](B, metaclass=M, *a, **k):
    pass


class A():
    pass


def f(a, b=1, /, c=2, *, d, e=3): pass
def f(a=1, /): pass
def f(a, /): pass
def f(*, a): pass
def f(**a): pass
def f(*a, **b): pass
lambda: 0
lambda a, b=1, /, c=2, *d, e, f=3, **g: 0
lambda a=1, /: 0
lambda *a: 0
lambda **a: 0
if a:
    pass
elif b:
    pass
elif c:
    pass
else:
    pass
while a:
    pass
else:
    pass
for (a, *b), c in d:
    pass
else:
    pass
with a as [b, *c], (d) as e:
    pass
with (a, b):
    pass
with (a, b) as c:
    pass
try:
    pass
except A:
    pass
except (A, B) as e:
    pass
except A, B:
    pass
except:
    pass
else:
    pass
finally:
    pass
try:
    pass
except* A:
    pass
except* (A, B) as e:
    pass
except* A, B:
    pass
try:
    pass
finally:
    pass
match a, *b:
    case -1 | +2 | 1 + 2j | -1 - 2j | 1.5 - 2J | "a" "b" | b"c" | None | True | False:
        pass
    case a.b.c | (d) | [] | () | [e, *f] | (g, *_) | {} | {**h}:
        pass
    case {1: a, "b": c, d.e: f, **g} | {-1: h,} | C() | C(a, b) | C(a, b=c) | d.E(f=g,):
        pass
    case *a, b if a:
        pass
    case (a | b) as c:
        pass
    case [*_, a] as b if b:
        pass
match -1:
    case _:
        pass
match (a):
    case a, :
        pass
type A = int
type A[T] = list[T]
type A[*Ts = *tuple[int]] = int
a if b else c
a or b and not c
not not a
a < b <= c != d is not e not in f in g is h > i >= j == k
-+~a
a ** -b
a + b - c * d / e // f % g @ h << i >> j & k ^ l | m
f(a, *b, c=d, *e, **f, g=h)
f(x for x in y)
f(*a for a in b)
f(a := 1)
f(a for a in b if c)
a[1:2:3, ::2, :, 1:, :2]
a[*b]
a[b, *c]
a[1:2, *c]
a[b := 1]
a[()]
a[(b, c)]
(a := 1)
[b := 1, 2]
()
(a,)
(*a, b)
[*a, *b]
{*a, b}
{**a, b: c, **d}
[*a for a in b]
{*a for a in b}
(*a for a in b)
{**a for a in b}
{a: b for a, b in c}
[a for a in b for c in d if e]
u"a" "b"
"a" f"b{c}" "d"
b"a" b"b"
t"a" t"b{c}"
t"{a=}" t"{b!r:>{c}}"
f"{a=!r:>10}" f"{b:{c}>{d}}" f"{e!s}" f"{f!a}"
...
1_000, 0x_ff, 0o17, 0b101, 1e10, 1j, 1.5J, 1.
print(a if b else c)
