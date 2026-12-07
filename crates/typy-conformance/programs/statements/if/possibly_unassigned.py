# requirement: TYP-14, CST-01
# expect: refused TY2007
def first(value: int) -> int:
    if value:
        result = value
    return result
