# requirement: LIB-01, DAT-01
# expect: runs
big = 18446744073709551616
print(max(big, 5), max(5, big), max(-big, 5), max(-big, -big - 1))
print(max(big, big * 1) == big, max(big + 1, big + 2))
