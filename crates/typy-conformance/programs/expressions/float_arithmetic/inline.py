# requirement: EXP-02, DAT-02
# expect: runs
def scaled(value: float, by: float) -> float:
    return value * by - value


inf = 1e400
print(0.1 + 0.2, 1.5 - 2.5, 1.5 * 2.5, -0.0 + 0.0, -0.0 * 1.0, 0.0 - 0.0, -0.0 - 0.0)
print(1e308 * 10.0, -1e308 * 10.0, inf - inf, inf * 0.0, 5e-324 * 0.5, 1e-200 * 1e-200)
print(scaled(2.5, 4.0), scaled(0.1, 3.0), 1.7976931348623157e308 + 1e292)
