# requirement: EXP-02, STD-07
# expect: runs
def power(base: float, exponent: int) -> float:
    return base ** exponent


print(power(1.5, 10 ** 2))
print(power(1.5, 10 ** 400))
