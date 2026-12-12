# requirement: EXP-03, STD-07
# expect: runs
def modulo(left: float, right: float) -> float:
    return left % right


print(7.5 // 2.0, modulo(7.5, 2.0))
print(modulo(1.0, -0.0))
