# requirement: LIB-01, STD-07
# expect: runs
def whole(value: float) -> int:
    return int(value)


print(whole(1e308))
print(whole(1e400))
