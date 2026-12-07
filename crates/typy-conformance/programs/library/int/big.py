# requirement: LIB-01, DAT-01
# expect: runs
big = 18446744073709551616
print(int(big), int(-big))
print(int(big) == big, int(big * big))
