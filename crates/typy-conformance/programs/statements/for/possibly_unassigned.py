# requirement: TYP-14, CST-02
# expect: refused TY2007
def last(limit: int) -> int:
    for i in range(limit):
        pass
    return i
