# requirement: EXP-30
# expect: runs
def number(value: float) -> float:
    return value


def nothing() -> None:
    return None


def whole(value: int) -> int:
    return value


zero = 0.0
negative = -zero
nan = zero * 1e400
big = 2 ** 80
same = big
t = True
x: int = True
text = 'ab' * 20
copy = text
print(nothing() is None, nothing() is not None, zero is negative, nan is nan, big is same)
print(t is x, whole(1) is x, number(2) is number(2), text is copy)
print(zero is not zero, t is not None, x is t is not None, zero < big is not None)
