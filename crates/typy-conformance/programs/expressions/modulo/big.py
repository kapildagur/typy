# requirement: EXP-03
# expect: runs
def remainder(left: int, right: int) -> int:
    return left % right


big = 3 ** 200
print(remainder(big, 7 ** 40), remainder(-big, 7 ** 40), remainder(big, -(7 ** 40)))
print(remainder(big, 10), remainder(5, big), remainder(-5, big), remainder(-big, -7))
print(remainder((1 << 192) - 1, (1 << 128) - 1), remainder(-(1 << 200), 3))
