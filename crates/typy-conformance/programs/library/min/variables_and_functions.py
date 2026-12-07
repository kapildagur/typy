# requirement: LIB-01, FUN-01
# expect: runs
def lowest(first: int, second: int, third: int) -> int:
    return min(first, second, third)


far = 340282366920938463463374607431768211456
print(lowest(3, -2, 9), lowest(far, far - 1, far + 1), lowest(-far, 0, far))
