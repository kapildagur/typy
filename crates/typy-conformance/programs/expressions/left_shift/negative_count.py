# requirement: EXP-05, STD-07, EXC-24
# expect: runs
def scaled(value: int, count: int) -> int:
    return (value * value) << count


print(scaled(3, 2))
print(scaled(1 << 70, 0 - 1))
print(3)
