# requirement: LIB-01, FUN-01
# expect: runs
def clamp(value: int, low: int, high: int) -> int:
    return max(low, min(value, high))


far = 18446744073709551616
print(clamp(15, 0, 10), clamp(-3, 0, 10), clamp(far, -far, far - 1))
