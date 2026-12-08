# requirement: EXC-24, STD-07, MEM-01
# expect: runs
def descend(depth: int, value: int) -> int:
    if depth == 0:
        return value << -1
    return descend(depth - 1, value * value)


def start(depth: int) -> int:
    held = 1 << 90
    return held + descend(depth, held)


print(1)
print(start(10))
