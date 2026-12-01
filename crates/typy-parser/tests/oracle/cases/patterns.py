# Every kind of pattern of a match statement.
match command.split():
    case [action]:
        pass
    case [action, obj]:
        pass
    case ["go", ("north" | "south" | "east" | "west") as direction]:
        pass
    case ["drop", *objects]:
        pass
    case [*_, last]:
        pass
    case ()| []:
        pass

match value:
    case 0 | 1 | -1 | 1.5 | -2.5j | 1 + 2j | -1 - 2j:
        pass
    case "text" "more" | b"bytes" | f"" :
        pass
    case None | True | False:
        pass
    case Point(x=0, y=0):
        pass
    case Point(0, 0) | module.Point(x, y=y):
        pass
    case Point():
        pass
    case {"key": value, 1: other, **rest}:
        pass
    case {}:
        pass
    case {module.CONSTANT: _}:
        pass
    case (first, second) if first > second:
        pass
    case first, *rest:
        pass
    case [a, [b, c], (d, e)]:
        pass
    case module.attribute.deeper:
        pass
    case _:
        pass

match x,:
    case _:
        pass

match *a, b:
    case _:
        pass

match = case = type = lazy = _ = 1
match(x)
type(x)
print(match, case, type, lazy, _)
