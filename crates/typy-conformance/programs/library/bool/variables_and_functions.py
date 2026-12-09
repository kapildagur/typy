# requirement: LIB-01, EXP-10, FUN-01
# expect: runs
def filled(text: str) -> bool:
    return bool(text)


found = bool(2 ** 70)
count = 0
for i in range(-2, 3):
    if bool(i):
        count = count + 1
print(found, count, filled(''), filled('y' * 30))
