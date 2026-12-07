# requirement: EXP-09, EXP-10
# expect: runs
count = 3
if count and None:
    print(1)
if 0 or count:
    print(2)
while count > 0 and not (count == 1 or None):
    count = count - 1
print(count, not (0 and count), 5 if count and True else 6)
