# requirement: CST-01, TYP-14
# expect: runs
count = 7
if count > 5:
    label = 18446744073709551616
else:
    label = 0
print(label)
if count:
    count = count * count
print(count)
