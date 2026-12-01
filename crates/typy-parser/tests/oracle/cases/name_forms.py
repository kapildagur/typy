"""Names, imports, parameters, call arguments, targets and decorators, in the forms the
parser's helpers build as CPython's Parser/action_helpers.c builds them."""

from __future__ import annotations

# Dotted names span their first name to their last; dots and ellipses count the level.
import a . b . c
import a\
    .b as c
import 𝐚.𝐛 as 𝐜, d
from . import a
from .. import a
from ... import a
from . . . import a
from .. ... . import a
from ...... import *
from .... a . b import c
from .lazy import x
from . lazy import x
lazy import a.b as c, d
lazy from . import (a, b,)
lazy from .lazy import x
lazy from ... a import b as c

# A relative module named __future__ is no future import, so != stays the operator.
from .__future__ import barry_as_FLUFL
x = 1 != 2

# Each name is read in NFKC, wherever it is written.
ｉf = ｐrint = ｅxec = 1
ﬁle = café = Ⅰ + µ
𝐱.𝐲 = 𝐳[𝐱]
𝐟(𝐚=1, **𝐛)
class 𝐂(𝐁, 𝐦𝐞𝐭𝐚𝐜𝐥𝐚𝐬𝐬=𝐌): pass
def 𝐠[𝐓, *𝐔, **𝐕](𝐱: 𝐓, /, 𝐲=1, *𝐳, 𝐤, **𝐰) -> 𝐔:
    global 𝐆
    try:
        pass
    except 𝐄 as 𝐞:
        pass
    match 𝐱:
        case 𝐲 if 𝐲:
            pass
        case {**𝐫}:
            pass
        case 𝐀(𝐤=𝐯) as 𝐬:
            pass
lambda 𝐚, *, 𝐛=1: 𝐚
print(exec)

# Parameters: positional-only, positional, keyword-only, each with or without defaults.
def f(a, /): pass
def f(a, /, b): pass
def f(a, /, b=1): pass
def f(a, b=1, /): pass
def f(a=1, /, b=2): pass
def f(a, b=1, /, c=2, *d, e, f=3, **g): pass
def f(a, b=1, /, *, c, d=2): pass
def f(a, /, b, c=1, *, d): pass
def f(*, a, b=1, c): pass
def f(*a, b=1, c, **d,): pass
def f(**a): pass
def f(a=1, *b): pass
def f(a: int = 1, /, *b: *Ts, c: str, **d: bytes) -> None: pass
async def f(a, /, *, b): pass
lambda a, /: 0
lambda a, b=1, /, c=2, *d, e, f=3, **g: 0
lambda *, a, b=1: 0
lambda **a,: 0
lambda a=1, /, *b: 0

# Call arguments: starred ones among the keywords follow the positional ones.
f()
f(a, *b, c=1, *d, **e)
f(*a, b=1, *c, **d)
f(a=1, *b)
f(**a, b=1)
f(a, b,)
f(x for x in y)
f((x for x in y), z)
f(a := 1, *b)
a(b)(c)[d](e).f = g
x.y(*a, b=1).z = 1
class A(*b, c=1, *d, **e): pass
class A(): pass
class A(b,): pass

# Targets: the elements of a tuple, a list or a starred target take its context.
*a, b = c
[*a] = b
(*a,) = b
*(a, b), = c
*[a, *b], = c
a, *b.c, d[e] = f
(a) = ((b)) = c
[a, [b, *c.d], (e[f], g)] = h
for *a, in b: pass
for (a, [b, *c]) in d: pass
with a as [b.c, d[e]], f as (g): pass
[x for *a, b in c]
{x for (a, [b]) in c}
{a: b for a.c, d[e] in f}
del a, (b, c), [d.e, f[g]], (h)
del (a,), [], ()
a.b: int
a[b]: int = 1
(a): int
((a.b)): int = 1
x.y -= 1
x[y] *= 1
(n := 1)
[y := 1, y ** 2]
type X = int
type Y[T] = list[T]


async def g():
    async for a.b, c[d] in e:
        pass
    async with f as (g, *h):
        pass


# Decorators join a definition, which keeps the place of its def or class.
@a
@b.c(d)
@x := y
@a if b else c
@lambda f: f
def f(): pass


@a

@b  # a comment between decorators
async def f(): pass


@a(*b, c=1)
class C: pass
