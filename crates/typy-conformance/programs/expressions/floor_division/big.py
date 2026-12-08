# requirement: EXP-03
# expect: runs
def quotient(left: int, right: int) -> int:
    return left // right


big = 3 ** 200
print(quotient(big, 7 ** 40), quotient(-big, 7 ** 40), quotient(big, -(7 ** 40)))
print(quotient(big, 10), quotient(1 << 64, 1 << 63), quotient(5, big), quotient(-5, big))
print(quotient((1 << 192) - 1, (1 << 128) - 1), quotient(-(1 << 200), 3))
