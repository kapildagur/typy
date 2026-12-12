# requirement: EXP-02, DAT-02
# expect: runs
def mean(total: int, count: int) -> float:
    return total / count


print(7 / 2, -7 / 2, 7 / -2, 1 / 3, 0 / 5, 0 / -5, 6 / 3, mean(10, 4))
print(2 ** 53 / 3, 4611686018427387903 / 3, -4611686018427387904 / 7, 1 / 4611686018427387903)
