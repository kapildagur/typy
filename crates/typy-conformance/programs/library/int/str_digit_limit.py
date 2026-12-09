# requirement: LIB-01, DAT-24, STD-07
# expect: runs
print(len(str(int('7' * 4300))))
print(int('7' * 4301))
