# requirement: DAT-24, STD-07, FUN-01
# expect: runs
def shown(value: int) -> str:
    return str(value)


print(len(shown(-10 ** 4299)))
print(shown(10 ** 4300))
