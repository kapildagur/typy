# requirement: CST-02
# expect: runs
def first_above(start: int, limit: int, bound: int) -> int:
    value = start
    while value < limit:
        if value > bound:
            found = value
            break
        value = value * 2
    else:
        found = -1
    return found


print(first_above(1, 1000, 100), first_above(1, 50, 100))
print(first_above(3, 18446744073709551616, 4611686018427387903))
