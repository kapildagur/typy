# requirement: TYP-14, CST-02
# expect: refused TY2007
def last(limit: int) -> int:
    i = 0
    while i < limit:
        seen = i
        i = i + 1
    return seen
