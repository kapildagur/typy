# requirement: LIB-01, STD-07
# expect: runs
def converted(n: int) -> float:
    return float(n)


print(converted(10 ** 308))
print(converted(10 ** 309))
