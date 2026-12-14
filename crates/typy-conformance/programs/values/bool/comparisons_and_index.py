# requirement: DAT-25, DAT-19
# expect: runs
def flag(value: bool) -> bool:
    return value


t = flag(True)
f = flag(False)
print(t == 1, f == 0, t == 1.0, t < 2.5, t > f, f < t <= 1, 1 < t, 0 == f, t != t)
print('ab'[t], 'ab'[f], 'xyz'[-t], t & f, t | f, t ^ t, t & 1, 1 & t, 3 | t, 2 ^ t, t & 3)
