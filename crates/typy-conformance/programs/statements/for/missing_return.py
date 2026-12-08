# requirement: CST-02, TYP-01
# expect: refused TY2008
def first(limit: int) -> int:
    for i in range(limit):
        return i
