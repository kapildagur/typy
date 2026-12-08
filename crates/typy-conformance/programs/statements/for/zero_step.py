# requirement: CST-03, STD-07, EXC-24
# expect: runs
def walk(step: int) -> int:
    total = 1 << 80
    for i in range(0, 10, step):
        total = total + i
    return total


print(walk(3))
print(walk(0))
