# requirement: FUN-01, DAT-01
# expect: runs
def grow(value: int) -> int:
    return value + 18446744073709551615


print(grow(1))
print(grow(grow(1)))
