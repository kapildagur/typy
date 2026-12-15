# requirement: TYP-45
# expect: refused TY2005
def pick(flag: bool) -> None:
    chosen: int = 1.5 if flag else 1
    print(chosen)


pick(True)
