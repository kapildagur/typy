# requirement: TYP-11, EXP-03, STD-07
# expect: runs
def number(value: float) -> float:
    return value


big = number(2 ** 80)
print(big // 3)
print(big // number(0))
