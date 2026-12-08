# requirement: CST-02, CST-03
# expect: runs
def count(start: int, stop: int, step: int) -> int:
    total = 0
    for i in range(start, stop, step):
        total = total + 1
    return total


step = 2
for i in range(0, 10, step):
    print(i)
for i in range(10, 0, step - 5):
    print(i)
print(count(0, 100, 7), count(100, 0, -7), count(0, 100, -1), count(5, 5, 3))
print(count(0, 1 << 70, 1 << 66), count(1 << 70, 0, -(1 << 66)))
