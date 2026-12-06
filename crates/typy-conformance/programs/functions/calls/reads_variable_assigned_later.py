# requirement: FUN-01, TYP-14
# expect: refused TY2007
def get() -> int:
    return base


print(get())
base = 1
