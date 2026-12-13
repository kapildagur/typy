# requirement: EXP-02, STD-07
# expect: runs
def power(base: float, exponent: int) -> float:
    return base ** exponent


print(power(0.0, 2), 0.0 ** 0.5, 0.0 ** -0.0)
print(power(-0.0, -1))
