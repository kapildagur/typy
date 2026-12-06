# requirement: FUN-01, TYP-14
# expect: refused TY2007
print(later())


def later() -> int:
    return 1
