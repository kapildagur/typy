# requirement: LIB-01, FUN-01
# expect: runs
def distance(start: int, end: int) -> int:
    return abs(end - start)


far = 18446744073709551616
print(distance(5, 2), distance(-far, far), distance(far, far))
