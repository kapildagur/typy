# requirement: DAT-03, SMT-01
# expect: runs
flag = True
print(flag)
flag = False
print(flag)
same: bool = flag
print(same)
