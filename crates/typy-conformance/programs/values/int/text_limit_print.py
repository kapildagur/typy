# requirement: DAT-24, STD-07
# expect: runs
big = 10 ** 4299
print(len(str(big)), len(repr(-big)), len(str(-big)))
print(big * 10)
