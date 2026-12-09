# requirement: DAT-24, STD-07
# expect: runs
seven = 7 ** 5000
print(len(repr(seven)), repr(seven + 1) == str(seven + 1))
print(repr(seven * seven))
