"""Typed Python: annotations, generics, type statements and type comments."""

from collections.abc import Callable
from typing import Final, Protocol, TypedDict, overload

count: int = 0
maybe: int | None = None
callback: Callable[[int, str], bool] | None = None
LIMIT: Final = 10
values = []  # type: list[int]
other = {}  # type:dict[str, int]
ignored = undefined_name  # type: ignore[name-defined]
also_ignored = 1  # type: ignore
spaced = 2  #   type:   ignore  [misc]

class Point(TypedDict):
    x: int
    y: int

class SupportsClose(Protocol):
    def close(self) -> None: ...

def first[T](items: list[T]) -> T:
    return items[0]

def bounded[T: (int, str), *Shape, **Parameters](value: T, *args: *Shape) -> T:
    return value

class Box[T = int]:
    def __init__(self, item: T) -> None:
        self.item = item

type Pair[T] = tuple[T, T]
type Nested = list[Nested] | int

@overload
def parse(text: str) -> int: ...
@overload
def parse(text: bytes) -> int: ...
def parse(text):  # type: (str | bytes) -> int
    return len(text)

def legacy(a,  # type: int
           b,  # type: str
           ):
    # type: (...) -> None
    pass

# Annotations of every form a type checker reads.
from collections.abc import Awaitable
from typing import Annotated, Concatenate, Literal, ParamSpec, Self, TypeIs, Unpack

class Node:
    parent: "Node | None"
    children: list["Node"]
    weight: Annotated[float, "kilograms", 0.5]
    mode: Literal["r", "w", b"x", 1, True, None] = "r"

    def clone(self) -> Self:
        return self

def walk[T: Node = Node, *Rest = *tuple[int, ...], **Options = [int, str]](
    root: T, *rest: *Rest, **options: Options.kwargs
) -> dict[str, list[tuple[int, ...]]] | None:
    return None

def is_text(value: object) -> TypeIs[str]:
    return isinstance(value, str)

def decorate[**P, R](function: Callable[Concatenate[int, P], Awaitable[R]]) -> Callable[P, R]: ...

def unpacked(*values: Unpack[tuple[int, str]]) -> None: ...

type Tree[T: (int, str) = int] = dict[T, "Tree[T]"] | list[Tree[T]]
annotated_only: int
lambda_default: Callable[[], int] = lambda: 0
x: int; y: str = "y"
