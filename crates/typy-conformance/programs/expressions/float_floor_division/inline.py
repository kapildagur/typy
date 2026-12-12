# requirement: EXP-02, EXP-03
# expect: runs
def floor(left: float, right: float) -> float:
    return left // right


def modulo(left: float, right: float) -> float:
    return left % right


print(7.5 // 2.0, -7.5 // 2.0, 7.5 // -2.0, 0.7 // 0.1, floor(-0.0, 2.0), floor(1.0, -3.0))
print(7.5 % 2.0, -7.5 % 2.0, 7.5 % -2.0, 0.7 % 0.1, modulo(-0.0, 2.0), modulo(6.0, -3.0))
inf = 1e400
print(1.0 // inf, -1.0 // inf, -1.0 % inf, 1.0 % -inf, inf // 2.0, inf % 2.0)
print(1e308 // 1e-308, 5e-324 // 1.0, 5e-324 % -1.0, (inf - inf) // 2.0, 2.5 % (inf - inf))
n = 7
print(n // 2.0, n % 2.5, 7.5 // n, -7.5 % n)
