# requirement: CST-02, SMT-03
# expect: runs
def first_above(bound: int, limit: int) -> int:
    for value in range(1, limit):
        if value * value > bound:
            found = value
            break
    else:
        found = -1
    return found


print(first_above(50, 100), first_above(50, 5))
for i in range(0):
    print(i)
else:
    print(0)
