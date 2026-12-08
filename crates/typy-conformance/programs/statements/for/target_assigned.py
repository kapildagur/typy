# requirement: CST-02, CST-03
# expect: runs
def runs(stop: int) -> int:
    count = 0
    for i in range(stop):
        i = i + 100
        stop = 0
        count = count + 1
    return count


print(runs(4))
i = -1
for i in range(3):
    print(i)
    i = 10
print(i)
