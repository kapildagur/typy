# requirement: TYP-04
# expect: runs
def bump(value: int) -> int:
    value = value + 1
    return value


print(bump(18446744073709551615))
