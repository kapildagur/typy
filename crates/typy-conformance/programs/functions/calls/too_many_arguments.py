# requirement: EXP-16
# expect: refused TY2006
def double(value: int) -> int:
    return value + value


print(double(1, 2))
