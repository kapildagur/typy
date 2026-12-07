# requirement: LIB-01, DAT-01
# expect: runs
big = 18446744073709551616
print(min(big, 5), min(5, big), min(-big, 5), min(big, -big, big + 1))
print(min(big, big * 1) == big, min(big + 2, big + 1))
