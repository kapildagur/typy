# requirement: EXP-05
# expect: runs
print(1 << 0, 1 << 1, 3 << 4, -3 << 4, 0 << 100)
print(1 << 61, 1 << 62, -1 << 62, -1 << 63)
