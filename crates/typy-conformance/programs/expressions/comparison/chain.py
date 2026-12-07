# requirement: EXP-06
# expect: runs
def seen(value: int) -> int:
    print(value)
    return value


big = 18446744073709551616
print(1 < 2 < 3, 1 < 3 < 2, 3 < 2 < 1, 1 < 2 <= 2 < 3 != 4)
print(-big < 0 < big, big < big + 1 <= big, 0 <= big * 2 > big)
print(seen(1) < seen(2) < seen(3))
print(seen(5) < seen(4) < seen(3))
