# requirement: EXP-05
# expect: runs
def scaled(value: int, count: int) -> int:
    return value << count


print(scaled(5, 64), scaled(-5, 64), scaled(1 << 100, 3), scaled(-(1 << 100), 65))
print(scaled(18446744073709551615, 1), scaled(0, 18446744073709551616))
