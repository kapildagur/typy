# requirement: EXP-02, EXP-03
# expect: runs
def ratio(left: float, right: float) -> float:
    return left / right


print(1.0 / 3.0, 7.5 / 2.5, -1.0 / 0.5, 1e-320 / 1e10, 1e300 / 1e-300, ratio(0.0, -2.0))
print(ratio(1.0, 4.0), (1e400 - 1e400) / 2.0, 1e400 / 1e400)
