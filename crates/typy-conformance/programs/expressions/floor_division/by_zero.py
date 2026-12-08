# requirement: EXP-03, STD-07, EXC-24
# expect: runs
def average(total: int, count: int) -> int:
    return total // count


print(average(10, 3))
print(average(3 ** 100, 0))
