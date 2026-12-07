# requirement: EXP-10, DIA-12
# expect: refused TY7000
def empty(text: str) -> int:
    if text:
        return 0
    return 1
