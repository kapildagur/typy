# requirement: CST-02, SMT-03
# expect: runs
def odd_total(limit: int) -> int:
    total = 0
    i = 0
    while True:
        i = i + 1
        if i > limit:
            break
        if i & 1 == 0:
            continue
        total = total + i
    return total


print(odd_total(10), odd_total(0), odd_total(1))
