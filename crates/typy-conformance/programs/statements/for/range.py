# requirement: CST-02, CST-03
# expect: runs
def total(start: int, stop: int) -> int:
    sum = 0
    for i in range(start, stop):
        sum = sum + i
    return sum


i = -1
for i in range(3):
    print(i)
print(i, total(1, 101), total(5, 5), total(-3, 3))
for big in range(18446744073709551614, 18446744073709551617):
    print(big)
