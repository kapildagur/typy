# requirement: DAT-19, DAT-03
# expect: runs
def flag(value: bool) -> bool:
    return value


t = flag(True)
f = flag(False)
print(t + 1, 1 + t, t - f, t * t, -t, +t, -f, t * 2.5, 1.5 + t, t / 2, t // 2, t % 2)
print(t ** 2, f ** 0, t << 3, t >> 1, 2 >> t, t * 'ab', 7 * f, t + t + t)
