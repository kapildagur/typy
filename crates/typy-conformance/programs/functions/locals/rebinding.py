# requirement: TYP-04, SMT-01, TYP-05, TYP-12
# expect: runs
def grow(value: int) -> int:
    total = value
    total = total + 18446744073709551615
    total += 1
    return total


print(grow(1))
