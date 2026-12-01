# Type comments in every place the grammar reads one (PEP 484).
def f(a,  # type: int
      b,  # type: str
      ):
    pass
def f(a,  # type: int
      *b,  # type: str
      **c  # type: str
      ):
    pass
def f(
    a,  # type: int
    b=1,  # type: str
):
    pass
def f(a, b):
    # type: (int, str) -> None
    pass
for x in y:  # type: int
    pass
with a as b:  # type: int
    pass
x = 1  # type: int
x = 1  # type: ignore[attr]
# A type: ignore that begins its line keeps the newline in its tag.
# type: ignore[line]
async def f():
    async with a as b:  # type: int
        pass
    async for x in y:  # type: int
        pass
