# requirement: FUN-01
# expect: runs
def outer() -> int:
    return inner() + 1


def inner() -> int:
    return 41


print(outer())
