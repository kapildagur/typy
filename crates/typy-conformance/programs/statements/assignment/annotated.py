# requirement: SMT-01, TYP-04
# expect: runs
count: int = 5
later: int
later = count + 2
print(count, later)
