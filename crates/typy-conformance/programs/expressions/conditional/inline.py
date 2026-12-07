# requirement: EXP-11
# expect: runs
print(1 if 2 else 3, 1 if 0 else 3, 1 if None else 3)
print(True if 5 > 3 else False, None if 1 else None)
print((10 if 0 else 20) if 1 else 30)
