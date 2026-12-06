# requirement: TYP-04
# expect: runs
def keep(value: int) -> int:
    first = value + 18446744073709551615
    second = first
    first = 1
    return second + first


print(keep(1))
