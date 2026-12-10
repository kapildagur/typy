# requirement: EXP-02, EXP-03
# expect: runs
def table(low: int, high: int) -> int:
    total = 0
    for a in range(low, high):
        for b in range(-5, 6):
            if b != 0:
                total = total * 7 + (a // b) * 3 + a % b
                total = total % 1000000007
    return total


lowest = -4611686018427387904
highest = 4611686018427387903
print(table(-12, 13), table(lowest, lowest + 5), table(highest - 4, highest + 1))
print(lowest // -1, lowest % -1, lowest // 1, lowest % 1, lowest // 2, lowest % 2)
print(highest // -1, highest % -1, highest // lowest, highest % lowest, lowest // highest)
print(lowest % highest, -7 // highest, -7 % highest, 7 // lowest, 7 % lowest)
print((lowest * 2) // -2, (highest + 1) % 3, 10 ** 30 // 7, -10 ** 30 % 7)
