# requirement: TYP-46, DAT-19
# expect: runs
def same(value: int) -> int:
    return value


x: int = True
z = same(True)
w = same(6)
print(x & z, x | w, 1 & x, 3 ^ z, w & x, x ^ x, w | 1)
