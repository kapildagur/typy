# requirement: EXP-16
# expect: runs
def pair(first: int, second: int) -> int:
    print(first, second)
    return first + second


print(pair(second=2, first=1))
