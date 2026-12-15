# requirement: TYP-11, EXP-02, TYP-01, TYP-13
# expect: runs
def half(value: float) -> float:
    return value


def pick(flag: bool) -> float:
    if flag:
        return 3
    return 0.5


def total(count: int) -> float:
    result: float = 0
    for i in range(count):
        result = result + i
    return result


x: float = 1
print(x, half(2), half(2.5), pick(True), pick(False), total(4), total(0))
big: float = 2 ** 70
print(big, half(big), big + 1, big / 2, -big)
x = 0.25
print(x, 1 if x else 2.5, x or 7, half(0) or 9, min(1, 2.5), max(big, 1.5), min(x, 2))
counter: float = 10
while counter > 7:
    counter = counter - 1
print(counter, str(counter), repr(big), int(half(3)), int(half(2.75)), float(half(4)))
