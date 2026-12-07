# requirement: EXP-09, FUN-01
# expect: runs
def first_set(a: int, b: int, c: int) -> int:
    return a or b or c


print(first_set(0, 0, 7), first_set(0, 18446744073709551616, 3), first_set(0, 0, 0))
