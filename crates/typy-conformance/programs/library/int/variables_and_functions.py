# requirement: LIB-01, FUN-01
# expect: runs
def doubled(value: int) -> int:
    return int(value) * 2


total = int(18446744073709551616)
print(doubled(21), doubled(total), int(total - 1))
