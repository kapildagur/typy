# requirement: EXP-02, TYP-11
# expect: runs
def mean(total: float, count: int) -> float:
    return total / count


n = 3
big = 2 ** 64 + 2 ** 11
print(1.5 + n, n - 1.5, n * 0.5, n / 2.5, 0.5 * -7, 2.5 - 2 ** 62, mean(7.5, n))
print(big + 0.0, 0.0 + big + 1, (2 ** 53 + 1) * 1.0, -(2 ** 70) * 1.0, 10 ** 308 * 10.0)
