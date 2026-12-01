# Statements that an earlier alternative of their rule fails to read and a later one parses.
with (a := b):
    pass
with (a for a in b):
    pass
match[x]: int
match(x).y: int = 1


async def f():
    async with ():
        pass
    async with (a for a in b):
        pass
    async with (a, b) as c:
        pass
from ... import a
