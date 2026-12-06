# requirement: EXP-05, FUN-01
# expect: runs
def inverted(value: int) -> int:
    return ~value


mask = 255
mask = ~mask
print(mask)
print(inverted(mask))
print(inverted(18446744073709551616) & 4294967295)
