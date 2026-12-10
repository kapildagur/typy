# requirement: EXP-10, LIB-01
# expect: runs
nan = 1e400 - 1e400
zero = 0.0
if nan:
    print('nan is true')
if not zero and not -0.0:
    print('zeros are false')
print(bool(0.5), bool(0.0), bool(nan), 'yes' if 1e-300 else 'no', zero or 2.5, 1.5 and 0.0)
print(min(2.5, 1.5, 3.5), max(2.5, 1.5, 3.5), min(-0.0, 0.0), max(0.0, -0.0))
print(min(nan, 1.0), min(1.0, nan), max(nan, 1.0), max(1.0, nan), max(1e400, 1.0, -1e400))
