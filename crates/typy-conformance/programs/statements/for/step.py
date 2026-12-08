# requirement: CST-02, CST-03
# expect: runs
def down(start: int, stop: int) -> int:
    count = 0
    for i in range(start, stop, -3):
        count = count + 1
    return count


for i in range(10, 0, -4):
    print(i)
for i in range(0, 10, 4):
    print(i)
print(down(10, 0), down(0, 10), down(-1, -2))
for big in range(0, 36893488147419103232, 18446744073709551616):
    print(big)
