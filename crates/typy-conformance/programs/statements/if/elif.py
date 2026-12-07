# requirement: CST-01
# expect: runs
def sign(value: int) -> int:
    if value < 0:
        return -1
    elif value == 0:
        return 0
    else:
        return 1


print(sign(-7), sign(0), sign(9), sign(-18446744073709551616))
