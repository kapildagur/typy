# requirement: EXP-02, EXP-04
# expect: runs
def power(base: float, exponent: int) -> float:
    return base ** exponent


def two_to(exponent: float) -> float:
    return 2.0 ** exponent


inf = 1e400
nan = inf - inf
print(1.5 ** 2, 2.5 ** -2, -2.0 ** 3, (-2.0) ** 3, (-2.0) ** -3, (-1.5) ** 2.0)
print(power(-0.0, 3), power(-0.0, 2), power(0.0, 0), power(nan, 0), power(-1.0, 7))
print(2 ** 0.5, 10 ** -0.5, two_to(0.5), two_to(-1074.0), two_to(-1075.0), two_to(1023.5))
print(0.5814600201410829 ** 1.3544717859608664, 3.200261985571288 ** -1.5260781756289337)
print(1.7976931348623157e308 ** 0.5, 1.000000500774043 ** -739369806.5937839)
print(inf ** 2, (-inf) ** 3, (-inf) ** -3, (-inf) ** 2.0, 0.5 ** inf, 2.0 ** -inf)
print(1.0 ** nan, nan ** 1.0, 2.0 ** nan, (-1.0) ** 1e400, 5e-324 ** 0.5, 1e-300 ** 2)
x = 1.0000000000000002
print(x ** 4503599627370496, x ** -4503599627370496.0, (-x) ** 3, 9 ** 0.25)
