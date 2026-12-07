# requirement: EXP-09, DAT-01
# expect: runs
big = 18446744073709551616
print(big and big + 1, 0 or big * 2, big or big * big, (big - big) and big)
