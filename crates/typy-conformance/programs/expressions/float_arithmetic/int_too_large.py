# requirement: EXP-02, STD-07
# expect: runs
def scaled(value: int) -> float:
    return value * 0.5


print(scaled(2 ** 1023))
print(scaled(10 ** 400))
