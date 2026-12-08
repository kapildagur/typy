# requirement: FUN-02, STD-07, EXC-24, MEM-01
# expect: runs
def descend(depth: int, held: int) -> int:
    return descend(depth + 1, held) + 1


print(1)
print(descend(0, 1 << 100))
