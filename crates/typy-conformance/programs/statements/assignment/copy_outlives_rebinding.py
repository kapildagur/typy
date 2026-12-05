# requirement: SMT-01, DAT-01
# expect: runs
first = 18446744073709551615 + 1
second = first
first = 1
print(first, second)
