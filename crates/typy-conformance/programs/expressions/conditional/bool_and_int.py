# requirement: TYP-45, EXP-11, DAT-03
# expect: runs
value = True if 2 else 3
other = 3 if not value else False
print(value, other, value + other)
