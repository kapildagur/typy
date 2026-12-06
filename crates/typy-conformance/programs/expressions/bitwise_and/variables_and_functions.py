# requirement: EXP-05, FUN-01
# expect: runs
def combined(left: int, right: int) -> int:
    return left & right


flags = 6
flags &= 18446744073709551615
print(flags)
print(combined(flags, 4611686018427387904))
