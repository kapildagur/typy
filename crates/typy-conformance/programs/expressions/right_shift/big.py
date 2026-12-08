# requirement: EXP-05
# expect: runs
def halved(value: int, count: int) -> int:
    return value >> count


big = 1 << 100
print(halved(big, 99), halved(-big, 99), halved(-big - 1, 99), halved(big + 5, 64))
print(halved((1 << 128) - 1, 64), halved(1 - (1 << 128), 64), halved(-5, big))
