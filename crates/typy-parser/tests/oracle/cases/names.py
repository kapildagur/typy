"""Names, keywords and soft keywords (LR 2.3)."""

ř_1 = 1
蛇 = 2
साँप = 3
ﬁⁿₐˡᵢᶻₐᵗᵢᵒₙ = 4
_private = __dunder__ = _ = 5
match = case = type = lazy = 6
True_ = None_ = 7
x = [match, case, type, lazy]
match x:
    case [1, *rest]:
        pass
    case _:
        pass
type Alias = int
lazy import json
if x is not None and x or not x:
    pass
async def coroutine():
    await coroutine()
    async with x:
        pass
    async for item in x:
        yield item
def generator():
    yield from ()
    nonlocal_name = lambda: None
    del nonlocal_name
    global ř_1
    assert True, "message"
    try:
        raise ValueError from None
    except ValueError as error:
        pass
    finally:
        pass
    with open("f") as handle, open("g"):
        pass
    return False
class Klass:
    continue_ = 1
from os import path as os_path
import sys
