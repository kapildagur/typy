# requirement: EXP-11, DAT-01
# expect: runs
big = 18446744073709551616
print(big * 2 if big else big + 1, -big if big < 0 else big - 1)
