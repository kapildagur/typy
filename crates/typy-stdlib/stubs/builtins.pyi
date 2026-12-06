"""The built-ins of TyPy, with the signatures typeshed gives CPython's, cut to what TyPy
provides end to end (ADR-0039). Each release adds what its runtime implements."""

class object:
    pass

class int:
    def __add__(self, value: int, /) -> int: ...
    def __sub__(self, value: int, /) -> int: ...
    def __mul__(self, value: int, /) -> int: ...
    def __and__(self, value: int, /) -> int: ...
    def __or__(self, value: int, /) -> int: ...
    def __xor__(self, value: int, /) -> int: ...

class bool(int):
    pass

class str:
    pass

class NoneType:
    pass

def print(*values: object, sep: str | None = " ", end: str | None = "\n") -> None: ...
