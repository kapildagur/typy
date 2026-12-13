# requirement: EXP-02, STD-07
# expect: runs
def power(base: float, exponent: int) -> float:
    return base ** exponent


print(power(10.0, 308), power(-10.0, 307))
print(power(-10.0, 309))
