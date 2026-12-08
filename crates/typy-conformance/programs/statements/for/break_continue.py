# requirement: CST-02, SMT-03
# expect: runs
def odd_total(limit: int) -> int:
    total = 0
    for i in range(limit + 10):
        if i > limit:
            break
        if i & 1 == 0:
            continue
        total = total + i
    return total


def first_square_above(bound: int) -> int:
    for i in range(bound):
        if i * i > bound:
            return i
    return bound


print(odd_total(10), odd_total(0), first_square_above(50), first_square_above(0))
