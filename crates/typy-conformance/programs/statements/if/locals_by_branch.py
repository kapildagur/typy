# requirement: CST-01, TYP-14
# expect: runs
def scaled(value: int, big: bool) -> int:
    if big:
        factor = 18446744073709551616
    else:
        factor = 2
    return value * factor


def kept(value: int, grow: bool) -> int:
    if grow:
        value = value + 340282366920938463463374607431768211456
    return value


def nested(a: int, b: int) -> int:
    if a > 0:
        if b > 0:
            total = a + b
        else:
            total = a - b
    else:
        total = -a
    return total


print(scaled(3, True), scaled(3, False), kept(1, True), kept(1, False))
print(nested(2, 3), nested(2, -3), nested(-4, 1))
