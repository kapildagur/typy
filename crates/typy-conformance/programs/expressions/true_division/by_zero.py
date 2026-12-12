# requirement: EXP-03, STD-07
# expect: runs
def mean(total: int, count: int) -> float:
    return total / count


print(mean(10, 4))
print(mean(10 ** 30, 0))
