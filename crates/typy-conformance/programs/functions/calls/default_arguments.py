# requirement: EXP-16, FUN-01
# expect: runs
def greet(name: str, greeting: str = 'Hello', *, times: int = 1, loud: bool = False) -> str:
    text = greeting + ', ' + name
    if loud:
        text = text + '!'
    return text * times


def scale(value: float, factor: float = 2) -> float:
    return value * factor


def maybe(flag: bool = True, missing: None = None) -> bool:
    return flag


print(greet('Ada'), greet('Ada', 'Hi'), greet('Ada', times=2), greet('Ada', loud=True))
print(scale(1.5), scale(3), scale(2, 0.5), maybe(), maybe(False))
