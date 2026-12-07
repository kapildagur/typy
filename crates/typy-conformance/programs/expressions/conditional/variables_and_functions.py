# requirement: EXP-11, FUN-01
# expect: runs
def magnitude(value: int) -> int:
    return value if value >= 0 else -value


small = 1 if magnitude(-4) > 3 else 2
print(magnitude(-5), magnitude(18446744073709551616), small)
