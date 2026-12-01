# Every kind of statement, in the forms the grammar gives each.
import os
import os.path as path, sys
from . import sibling
from .. import parent as p
from ...package.module import (name, other as alias,)
from __future__ import annotations
from module import *
lazy import json
lazy from collections import OrderedDict

x = 1
x: int = 2
y: list[int]
(z): int = 3
a.b: str = "c"
d[0]: float
x = y = z = 0
a, *b = c, d = [1, 2, 3]
x += 1; x -= 1; x *= 2; x @= m; x /= 2; x //= 2; x %= 3; x **= 2
x <<= 1; x >>= 1; x &= 1; x |= 1; x ^= 1
del a, b[0], c.d
del (e), [f]
global g
assert x, "message"
assert y
pass

def scope():
    nonlocal_value = 1

    def inner():
        nonlocal nonlocal_value
        return nonlocal_value

    return inner

if a:
    pass
elif b:
    pass
elif c:
    pass
else:
    pass

while x:
    break
else:
    continue_value = 1

for i, j in pairs:
    continue
else:
    pass

with open(f) as handle, lock:
    pass

with (open(f) as first, open(g) as second,):
    pass

with (yield):
    pass

try:
    pass
except ValueError as error:
    raise TypeError("wrapped") from error
except (KeyError, IndexError):
    raise
except OSError, RuntimeError:
    pass
except:
    pass
else:
    pass
finally:
    pass

try:
    pass
except* ValueError:
    pass
except* TypeError as group:
    pass

try:
    pass
finally:
    pass


async def asynchronous():
    async for item in source:
        await item
    async with manager as value:
        pass
    return [x async for x in source if await x]


@decorator
@decorator.attribute(argument)
@(lambda f: f)
class Derived(Base, metaclass=Meta, **options):
    """A docstring."""

    attribute: int = 0

    def method[T: int, *Ts, **P](self, value: T = 0) -> T:
        return value


class Empty: pass
class Generic[T = int, U: (int, str) = str, *Ts = *tuple[int], **P = [int]]: ...

type Alias = int
type Pair[T] = tuple[T, T]

def generator():
    yield
    yield 1
    yield from range(3)
    x = yield 2
    return
