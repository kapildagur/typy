# requirement: LIB-01, DAT-01
# expect: runs
def whole(value: float) -> int:
    return int(value)


print(int(2.7), int(-2.7), whole(-0.0), whole(5e-324), whole(-0.999), int(1e18))
print(whole(4503599627370495.5), whole(2.0 ** 63), whole(-2.0 ** 64), int(1e22))
print(whole(1e308) % 1000000007, whole(-1.7976931348623157e308) // 10 ** 300)
print(int(float('123.9')) + 1, int(7 / 2), int(-7 / 2))
