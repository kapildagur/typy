# requirement: TYP-01, EXP-16
# expect: refused TY2001
def double(value: int) -> int:
    return value + value


print(double(print()))
