# requirement: EXP-04, FUN-01
# expect: runs
def square(value: int) -> int:
    return value ** 2


def cube(value: int) -> int:
    return value ** 3


base = 18446744073709551616
print(cube(base), square(-5), cube(square(3)))
total = (base + 1) ** 2
print(total, total ** 0, total ** 1)
