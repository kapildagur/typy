# requirement: DAT-04, TYP-01
# expect: refused TY2001
def twice(value: int) -> int:
    return value + value


print(twice(None))
